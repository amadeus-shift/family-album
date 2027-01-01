//! The window, and which of its faces is shown.

use crate::core::{Core, Result};
use crate::{gallery, people, start, tr};
use adw::prelude::*;
use family_album_node::{View, Where};
use gtk::{gdk, gio, glib};
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::path::PathBuf;
use std::rc::Rc;

pub struct Shown {
    pub core: Core,
    pub window: adw::ApplicationWindow,
    pub toasts: adw::ToastOverlay,
    pub pages: adw::NavigationView,
    pub view: RefCell<Option<Rc<View>>>,
    faces: gtk::Stack,
    welcome: start::Start,
    photos: gallery::Gallery,
    albums: gallery::Albums,
    people: people::People,
    asks: RefCell<Vec<i64>>,
    /// What has been told outside the window already. None before the first look.
    told: RefCell<Option<HashSet<i64>>>,
    /// The album that is open; new pictures go there.
    pub into: Cell<Option<i64>>,
    pub open: RefCell<Option<(i64, Rc<gallery::Gallery>)>>,
}

impl Shown {
    /// Says what went wrong, or goes on.
    pub fn tell<T>(&self, result: Result<T>) -> Option<T> {
        result.map_err(|why| self.toasts.add_toast(adw::Toast::new(&why))).ok()
    }

    pub async fn refresh(self: &Rc<Self>) {
        let Some(view) = self.tell(self.core.view().await) else { return };
        let view = Rc::new(view);
        self.view.replace(Some(view.clone()));
        if let Where::Inside | Where::Removed = view.place {
            self.photos.show(self, &view, None);
            self.albums.show(self, &view);
            let open = self.open.borrow().clone();
            if let Some((id, inside)) = open {
                inside.show(self, &view, Some(id));
            }
            self.people.show(self, &view);
            self.faces.set_visible_child_name("family");
            self.ask(&view);
            self.notify(&view);
        } else {
            self.welcome.show(&view.place);
            self.faces.set_visible_child_name("start");
        }
        let add = self.window.lookup_action("add").and_downcast::<gio::SimpleAction>().expect("added below");
        add.set_enabled(matches!(view.place, Where::Inside));
    }

    /// Somebody stands at the door. Comes over whatever is open, once for each.
    fn ask(self: &Rc<Self>, view: &View) {
        for asking in &view.asking {
            if !self.asks.borrow().contains(&asking.id) {
                self.asks.borrow_mut().push(asking.id);
                people::let_in(self, asking.id, &asking.name, &asking.invited_by);
            }
        }
    }

    /// Tells the desktop who waits and who wrote, unless somebody is looking at the window.
    fn notify(&self, view: &View) {
        let asking = view.asking.iter().map(|a| (a.id, tr("{} will dazu", "{} wants to join").replace("{}", &a.name), view.family.clone()));
        let said = view.families.iter().flat_map(|f| &f.said).map(|s| (s.id, s.by.clone(), s.text.clone()));
        let all: Vec<_> = asking.chain(said).collect();
        let ids: HashSet<i64> = all.iter().map(|(id, ..)| *id).collect();
        let Some(told) = self.told.replace(Some(ids)) else { return };
        let Some(app) = self.window.application().filter(|_| !self.window.is_active()) else { return };
        for (id, title, body) in all.iter().filter(|(id, ..)| !told.contains(id)) {
            let note = gio::Notification::new(title);
            note.set_body(Some(body));
            app.send_notification(Some(&id.to_string()), &note);
        }
    }

    pub async fn add(self: &Rc<Self>, files: Vec<PathBuf>) {
        let Some(view) = self.view.borrow().clone() else { return };
        let into = self.into.get();
        let (all, mut new) = (files.len(), 0);
        let toast = adw::Toast::builder().timeout(0).build();
        for (i, file) in files.into_iter().enumerate() {
            toast.set_title(&tr("{} von {} hineingelegt", "{} of {} added").replacen("{}", &i.to_string(), 1).replacen("{}", &all.to_string(), 1));
            if i == 0 {
                self.toasts.add_toast(toast.clone());
            }
            let name = file.file_name().unwrap_or_default().to_string_lossy().into_owned();
            match self.core.add(view.id, into, file).await {
                Ok(true) => new += 1,
                Ok(false) => {}
                Err(why) => self.toasts.add_toast(adw::Toast::new(&format!("{name}: {why}"))),
            }
            self.refresh().await;
        }
        toast.dismiss();
        if new < all {
            self.toasts.add_toast(adw::Toast::new(&tr("{} neue Bilder", "{} new pictures").replace("{}", &new.to_string())));
        }
    }
}

fn menu() -> gio::Menu {
    let menu = gio::Menu::new();
    menu.append(Some(&tr("_Tastenkürzel", "_Keyboard Shortcuts")), Some("win.shortcuts"));
    menu.append(Some(&tr("_Info zu Leporello", "_About Leporello")), Some("app.about"));
    menu.append(Some(&tr("_Beenden", "_Quit")), Some("app.quit"));
    menu
}

pub fn open(app: &adw::Application) {
    let window = adw::ApplicationWindow::builder().application(app).title("Leporello").default_width(1000).default_height(720).width_request(360).height_request(294).build();
    let wait = adw::ToolbarView::builder().content(&adw::Spinner::builder().width_request(48).height_request(48).halign(gtk::Align::Center).valign(gtk::Align::Center).build()).build();
    wait.add_top_bar(&adw::HeaderBar::builder().show_title(false).build());
    window.set_content(Some(&wait));
    window.present();
    glib::spawn_future_local(async move {
        match gio::spawn_blocking(Core::open).await.unwrap_or_else(|_| Err("stopped".into())) {
            Ok((core, rings)) => fill(window, core, rings).await,
            Err(why) => wait.set_content(Some(&adw::StatusPage::builder().icon_name("dialog-error-symbolic").title(tr("Leporello startet nicht", "Leporello Cannot Start")).description(glib::markup_escape_text(&why)).build())),
        }
    });
}

async fn fill(window: adw::ApplicationWindow, core: Core, rings: async_channel::Receiver<()>) {
    let (photos, albums, people, welcome) = (gallery::Gallery::new(), gallery::Albums::new(), people::People::new(), start::Start::new());
    let stack = adw::ViewStack::builder().enable_transitions(true).build();
    stack.add_titled_with_icon(photos.widget(), Some("photos"), &tr("Fotos", "Photos"), "image-x-generic-symbolic");
    stack.add_titled_with_icon(albums.widget(), Some("albums"), &tr("Alben", "Albums"), "folder-symbolic");
    stack.add_titled_with_icon(people.widget(), Some("people"), &tr("Familie", "Family"), "system-users-symbolic");

    let header = adw::HeaderBar::new();
    header.set_title_widget(Some(&adw::ViewSwitcher::builder().stack(&stack).policy(adw::ViewSwitcherPolicy::Wide).build()));
    let more = gio::Menu::new();
    more.append(Some(&tr("_Neues Album …", "_New Album…")), Some("win.album"));
    let add = adw::SplitButton::builder().icon_name("list-add-symbolic").tooltip_text(tr("Bilder hineinlegen", "Add Pictures")).dropdown_tooltip(tr("Mehr", "More")).menu_model(&more).action_name("win.add").build();
    header.pack_start(&add);
    header.pack_end(&gtk::MenuButton::builder().icon_name("open-menu-symbolic").tooltip_text(tr("Hauptmenü", "Main Menu")).menu_model(&menu()).primary(true).build());
    let switcher = adw::ViewSwitcherBar::builder().stack(&stack).build();
    let main = adw::ToolbarView::builder().content(&stack).build();
    main.add_top_bar(&header);
    main.add_bottom_bar(&switcher);
    let pages = adw::NavigationView::new();
    pages.add(&adw::NavigationPage::builder().child(&main).title("Leporello").tag("main").build());

    let faces = gtk::Stack::builder().transition_type(gtk::StackTransitionType::Crossfade).build();
    faces.add_named(welcome.widget(), Some("start"));
    faces.add_named(&pages, Some("family"));
    let toasts = adw::ToastOverlay::new();
    toasts.set_child(Some(&faces));

    // On a narrow window the switcher moves down, as GNOME wants it.
    let narrow = adw::Breakpoint::new(adw::BreakpointCondition::parse("max-width: 550sp").expect("valid"));
    narrow.add_setter(&switcher, "reveal", Some(&true.to_value()));
    narrow.add_setter(&header, "title-widget", Some(&None::<gtk::Widget>.to_value()));
    window.add_breakpoint(narrow);

    let shown = Rc::new(Shown { core, window: window.clone(), toasts: toasts.clone(), pages, view: RefCell::default(), faces, welcome, photos, albums, people, asks: RefCell::default(), told: RefCell::default(), into: Cell::default(), open: RefCell::default() });
    shown.welcome.connect(&shown);
    shown.people.connect(&shown);

    let choose = gio::ActionEntry::builder("add").activate(glib::clone!(#[strong] shown, move |_: &adw::ApplicationWindow, _, _| {
        glib::spawn_future_local(glib::clone!(#[strong] shown, async move {
            let filter = gtk::FileFilter::new();
            filter.add_mime_type("image/*");
            let dialog = gtk::FileDialog::builder().title(tr("Bilder hineinlegen", "Add Pictures")).default_filter(&filter).build();
            let Ok(files) = dialog.open_multiple_future(Some(&shown.window)).await else { return };
            shown.add(files.iter::<gio::File>().flatten().filter_map(|f| f.path()).collect()).await;
        }));
    })).build();
    let keys = gio::ActionEntry::builder("shortcuts").activate(|window: &adw::ApplicationWindow, _, _| shortcuts().present(Some(window))).build();
    let album = gio::ActionEntry::builder("album").activate(glib::clone!(#[strong] shown, move |_: &adw::ApplicationWindow, _, _| gallery::new_album(&shown))).build();
    window.add_action_entries([choose, keys, album]);
    // Closed is not gone: the family still gets its pictures. «Beenden» ends it.
    window.connect_close_request(glib::clone!(#[strong] shown, move |window| {
        if !shown.view.borrow().as_ref().is_some_and(|v| matches!(v.place, Where::Inside)) {
            return glib::Propagation::Proceed;
        }
        window.set_visible(false);
        glib::Propagation::Stop
    }));

    let drop = gtk::DropTarget::new(gdk::FileList::static_type(), gdk::DragAction::COPY);
    drop.connect_drop(glib::clone!(#[strong] shown, move |_, files, _, _| {
        let Ok(files) = files.get::<gdk::FileList>() else { return false };
        if !shown.view.borrow().as_ref().is_some_and(|v| matches!(v.place, Where::Inside)) {
            return false;
        }
        let files = files.files().iter().filter_map(|f| f.path()).collect();
        glib::spawn_future_local(glib::clone!(#[strong] shown, async move { shown.add(files).await }));
        true
    }));
    window.add_controller(drop);

    // Whoever looks at it counts as being there. In the background it asks less often.
    let active = glib::clone!(#[strong] shown, move |window: &adw::ApplicationWindow| {
        let here = window.is_active();
        shown.core.album.pace(if here { 1_000 } else { 5_000 });
        if here {
            glib::spawn_future_local(glib::clone!(#[strong] shown, async move { let _ = shown.core.run(|a| a.opened()).await; }));
        }
    });
    active(&window);
    window.connect_is_active_notify(active);

    shown.refresh().await;
    window.set_content(Some(&toasts));
    while rings.recv().await.is_ok() {
        shown.refresh().await;
        // Many changes at once need not be drawn one by one.
        glib::timeout_future(std::time::Duration::from_millis(300)).await;
    }
}

fn shortcuts() -> adw::ShortcutsDialog {
    let dialog = adw::ShortcutsDialog::new();
    let section = adw::ShortcutsSection::new(None);
    for (title, keys) in [
        (tr("Bilder hineinlegen", "Add Pictures"), "<Control>o"),
        (tr("Neues Album", "New Album"), "<Control>n"),
        (tr("Nächstes Bild", "Next Picture"), "Right"),
        (tr("Voriges Bild", "Previous Picture"), "Left"),
        (tr("Vollbild", "Fullscreen"), "F11"),
        (tr("Tastenkürzel", "Keyboard Shortcuts"), "<Control>question"),
        (tr("Beenden", "Quit"), "<Control>q"),
    ] {
        section.add(adw::ShortcutsItem::new(&title, keys));
    }
    dialog.add(section);
    dialog
}

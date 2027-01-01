//! Pictures in a grid, albums as covers, and one picture in full.

use crate::core::{paint, Core};
use crate::tr;
use crate::window::Shown;
use adw::prelude::*;
use adw::subclass::prelude::*;
use family_album_node::{CommentView, PictureView, View, Whereabouts};
use gtk::{gdk, gio, glib};
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;

/// Previews kept ready; each takes almost 1 MB.
const READY: usize = 300;

thread_local! {
    static PREVIEWS: RefCell<VecDeque<(i64, gdk::Texture)>> = const { RefCell::new(VecDeque::new()) };
}

mod tile {
    use super::*;

    /// A square picture that fills the width it gets.
    #[derive(Default)]
    pub struct Tile {
        pub picture: gtk::Picture,
        pub shows: Cell<i64>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Tile {
        const NAME: &'static str = "LeporelloTile";
        type Type = super::Tile;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for Tile {
        fn constructed(&self) {
            self.parent_constructed();
            self.picture.set_content_fit(gtk::ContentFit::Cover);
            self.picture.set_can_shrink(true);
            self.picture.set_parent(&*self.obj());
            self.obj().set_overflow(gtk::Overflow::Hidden);
            self.obj().add_css_class("card");
        }

        fn dispose(&self) {
            self.picture.unparent();
        }
    }

    impl WidgetImpl for Tile {
        fn request_mode(&self) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::HeightForWidth
        }

        fn measure(&self, orientation: gtk::Orientation, for_size: i32) -> (i32, i32, i32, i32) {
            let side = if orientation == gtk::Orientation::Vertical && for_size > 0 { for_size } else { 104 };
            (side, side.max(if for_size > 0 { 0 } else { 168 }), -1, -1)
        }

        fn size_allocate(&self, width: i32, height: i32, baseline: i32) {
            self.picture.allocate(width, height, baseline, None);
        }
    }
}

glib::wrapper! {
    pub struct Tile(ObjectSubclass<tile::Tile>) @extends gtk::Widget, @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Tile {
    fn new() -> Self {
        glib::Object::new()
    }

    fn clear(&self) {
        self.imp().shows.set(0);
        self.imp().picture.set_paintable(gdk::Paintable::NONE);
    }

    /// Fills itself as soon as the preview is here, also if that has yet to arrive.
    fn show(&self, core: &Core, id: i64) {
        self.imp().shows.set(id);
        let ready = PREVIEWS.with_borrow(|p| p.iter().find(|(i, _)| *i == id).map(|(_, t)| t.clone()));
        self.imp().picture.set_paintable(ready.as_ref());
        if ready.is_some() {
            return;
        }
        let core = core.clone();
        glib::spawn_future_local(glib::clone!(#[weak(rename_to = tile)] self, async move {
            let mut wait = 500;
            while tile.imp().shows.get() == id {
                if let Some(texture) = core.preview(id).await {
                    PREVIEWS.with_borrow_mut(|p| {
                        p.push_back((id, texture.clone()));
                        if p.len() > READY {
                            p.pop_front();
                        }
                    });
                    if tile.imp().shows.get() == id {
                        tile.imp().picture.set_paintable(Some(&texture));
                    }
                    return;
                }
                glib::timeout_future(std::time::Duration::from_millis(wait)).await;
                wait = (wait * 2).min(4_000);
            }
        }));
    }
}

/// The day a picture was taken, as the desktop writes dates.
fn day(taken: i64) -> String {
    glib::DateTime::from_unix_utc(taken).and_then(|t| t.format("%-d. %B %Y")).map(Into::into).unwrap_or_default()
}

fn year(taken: i64) -> Option<i32> {
    glib::DateTime::from_unix_utc(taken).ok().map(|t| t.year())
}

/// Newest first. Those in no album belong to the one of their year.
fn pictures(view: &View, album: Option<i64>) -> Vec<PictureView> {
    let of = album.and_then(|id| view.albums.iter().find(|a| a.id == id)).and_then(|a| a.year);
    let inside = |block: Option<i64>, taken: i64| album.is_none() || block == album || block.is_none() && of.is_some() && of == year(taken);
    let mut all: Vec<PictureView> = view.blocks.iter().flat_map(|b| b.pictures.iter().filter(|p| inside(b.album, p.taken))).map(copy).collect();
    all.sort_by_key(|p| (std::cmp::Reverse(p.taken), p.id));
    all
}

fn copy(p: &PictureView) -> PictureView {
    PictureView { id: p.id, taken: p.taken, by: p.by.clone(), may_delete: p.may_delete, width: p.width, height: p.height, bytes: p.bytes, video_seconds: p.video_seconds, mime: p.mime.clone(), comments: p.comments, new: p.new, said: None }
}

/// All pictures, or those of one album.
pub struct Gallery {
    faces: gtk::Stack,
    grid: gtk::GridView,
    store: gio::ListStore,
    ids: RefCell<Vec<i64>>,
}

impl Gallery {
    pub fn new() -> Self {
        let store = gio::ListStore::new::<glib::BoxedAnyObject>();
        let grid = gtk::GridView::builder().model(&gtk::NoSelection::new(Some(store.clone()))).min_columns(3).max_columns(12).single_click_activate(true).build();
        let empty = adw::StatusPage::builder().icon_name("image-x-generic-symbolic").title(tr("Noch leer", "Still Empty"))
            .description(tr("Zieh Bilder hierher oder öffne sie mit dem Plus.", "Drag pictures here or open them with the plus.")).build();
        let scroll = gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::Never).child(&grid).build();
        let faces = gtk::Stack::new();
        faces.add_named(&empty, Some("empty"));
        faces.add_named(&scroll, Some("grid"));
        Self { faces, grid, store, ids: RefCell::default() }
    }

    pub fn widget(&self) -> &gtk::Stack {
        &self.faces
    }

    pub fn show(&self, shown: &Rc<Shown>, view: &View, album: Option<i64>) {
        if self.grid.factory().is_none() {
            self.connect(shown);
        }
        let all = pictures(view, album);
        let ids: Vec<i64> = all.iter().map(|p| p.id).collect();
        let old = self.ids.replace(ids.clone());
        // Only what changed, so that the grid stays where it is.
        let same = old.iter().zip(&ids).take_while(|(a, b)| a == b).count();
        let tail = old[same..].iter().rev().zip(ids[same..].iter().rev()).take_while(|(a, b)| a == b).count();
        let new: Vec<glib::BoxedAnyObject> = all.into_iter().skip(same).take(ids.len() - same - tail).map(glib::BoxedAnyObject::new).collect();
        if !new.is_empty() || old.len() != ids.len() {
            self.store.splice(same as u32, (old.len() - same - tail) as u32, &new);
        }
        self.faces.set_visible_child_name(if ids.is_empty() { "empty" } else { "grid" });
    }

    fn connect(&self, shown: &Rc<Shown>) {
        let factory = gtk::SignalListItemFactory::new();
        factory.connect_setup(|_, item| item.downcast_ref::<gtk::ListItem>().expect("a list item").set_child(Some(&Tile::new())));
        let core = shown.core.clone();
        factory.connect_bind(move |_, item| {
            let item = item.downcast_ref::<gtk::ListItem>().expect("a list item");
            let (Some(tile), Some(picture)) = (item.child().and_downcast::<Tile>(), item.item().and_downcast::<glib::BoxedAnyObject>()) else { return };
            let picture = picture.borrow::<PictureView>();
            tile.show(&core, picture.id);
            item.set_accessible_label(&format!("{}, {}", tr("Foto", "Photo"), day(picture.taken)));
        });
        factory.connect_unbind(|_, item| {
            if let Some(tile) = item.downcast_ref::<gtk::ListItem>().and_then(|i| i.child()).and_downcast::<Tile>() {
                tile.clear();
            }
        });
        self.grid.set_factory(Some(&factory));
        let store = self.store.clone();
        self.grid.connect_activate(glib::clone!(#[strong] shown, move |_, at| Viewer::open(&shown, &store, at)));
    }
}

/// What the family says about a picture.
struct Talk {
    whole: adw::ToolbarView,
    faces: gtk::Stack,
    list: gtk::ListBox,
    entry: gtk::Entry,
    send: gtk::Button,
    now: RefCell<String>,
}

impl Talk {
    fn new() -> Self {
        let list = gtk::ListBox::builder().selection_mode(gtk::SelectionMode::None).build();
        // Lets the colour of the sidebar through.
        list.add_css_class("navigation-sidebar");
        let faces = gtk::Stack::new();
        let empty = adw::StatusPage::builder().title(tr("Noch keine Kommentare", "No Comments Yet")).build();
        empty.add_css_class("compact");
        faces.add_named(&empty, Some("empty"));
        faces.add_named(&gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::Never).child(&list).build(), Some("all"));
        let entry = gtk::Entry::builder().placeholder_text(tr("Kommentar schreiben", "Write a Comment")).hexpand(true).build();
        let send = gtk::Button::builder().icon_name("go-up-symbolic").tooltip_text(tr("Senden", "Send")).sensitive(false).valign(gtk::Align::Center).build();
        send.add_css_class("circular");
        send.add_css_class("suggested-action");
        entry.connect_changed(glib::clone!(#[weak] send, move |e| send.set_sensitive(!e.text().trim().is_empty())));
        let bottom = gtk::Box::builder().spacing(6).margin_start(12).margin_end(12).margin_top(6).margin_bottom(12).build();
        bottom.append(&entry);
        bottom.append(&send);
        let whole = adw::ToolbarView::builder().content(&faces).build();
        whole.add_bottom_bar(&bottom);
        Self { whole, faces, list, entry, send, now: RefCell::default() }
    }

    fn show(&self, picture: i64, comments: &[CommentView]) {
        let feelings = |c: &CommentView| c.reactions.iter().map(|r| if r.by.len() > 1 { format!("{} {}", r.emoji, r.by.len()) } else { r.emoji.clone() }).collect::<Vec<_>>().join("  ");
        let now = comments.iter().map(|c| format!("{}{}{}", c.id, c.text, feelings(c))).chain([picture.to_string()]).collect::<Vec<_>>().join("\n");
        if self.now.replace(now.clone()) == now {
            return;
        }
        self.list.remove_all();
        for c in comments {
            let (who, text, what) = (gtk::Label::builder().label(&c.by).xalign(0.).build(), gtk::Label::builder().label(&c.text).xalign(0.).wrap(true).wrap_mode(gtk::pango::WrapMode::WordChar).selectable(true).build(), gtk::Label::builder().label(feelings(c)).xalign(0.).build());
            who.add_css_class("caption-heading");
            let words = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(3).hexpand(true).build();
            words.append(&who);
            words.append(&text);
            if !c.reactions.is_empty() {
                words.append(&what);
            }
            let row = gtk::Box::builder().spacing(12).margin_start(if c.answers.is_some() { 48 } else { 12 }).margin_end(12).margin_top(9).margin_bottom(9).build();
            row.append(&adw::Avatar::builder().size(32).text(&c.by).show_initials(true).valign(gtk::Align::Start).build());
            row.append(&words);
            self.list.append(&gtk::ListBoxRow::builder().child(&row).activatable(false).build());
        }
        self.faces.set_visible_child_name(if comments.is_empty() { "empty" } else { "all" });
    }
}

/// One picture in full, with its neighbours beside it.
struct Viewer {
    shown: Rc<Shown>,
    store: gio::ListStore,
    at: Cell<u32>,
    picture: gtk::Picture,
    faces: gtk::Stack,
    title: adw::WindowTitle,
    back: gtk::Button,
    next: gtk::Button,
    original: RefCell<Option<glib::Bytes>>,
    save: gtk::Button,
    talk: Talk,
}

fn arrow(icon: &str, tip: &str, side: gtk::Align) -> gtk::Button {
    let button = gtk::Button::builder().icon_name(icon).tooltip_text(tip).halign(side).valign(gtk::Align::Center).margin_start(12).margin_end(12).build();
    button.add_css_class("circular");
    button.add_css_class("osd");
    button
}

impl Viewer {
    fn open(shown: &Rc<Shown>, store: &gio::ListStore, at: u32) {
        let picture = gtk::Picture::builder().content_fit(gtk::ContentFit::ScaleDown).build();
        let faces = gtk::Stack::builder().transition_type(gtk::StackTransitionType::Crossfade).transition_duration(150).build();
        faces.add_named(&adw::Spinner::builder().width_request(48).height_request(48).halign(gtk::Align::Center).valign(gtk::Align::Center).build(), Some("wait"));
        faces.add_named(&picture, Some("picture"));
        faces.add_named(&adw::StatusPage::builder().icon_name("image-missing-symbolic").title(tr("Hier nicht zu sehen", "Cannot Be Shown Here")).description(tr("Das Original ist da und lässt sich speichern.", "The original is here and can be saved.")).build(), Some("other"));
        let (back, next) = (arrow("go-previous-symbolic", &tr("Voriges Bild", "Previous Picture"), gtk::Align::Start), arrow("go-next-symbolic", &tr("Nächstes Bild", "Next Picture"), gtk::Align::End));
        let over = gtk::Overlay::builder().child(&faces).build();
        over.add_overlay(&back);
        over.add_overlay(&next);
        let (title, header) = (adw::WindowTitle::new("", ""), adw::HeaderBar::new());
        header.set_title_widget(Some(&title));
        let save = gtk::Button::builder().icon_name("document-save-symbolic").tooltip_text(tr("Original speichern", "Save Original")).build();
        header.pack_end(&save);
        let talk = Talk::new();
        let side = adw::OverlaySplitView::builder().content(&over).sidebar(&talk.whole).sidebar_position(gtk::PackType::End).show_sidebar(false).min_sidebar_width(280.).max_sidebar_width(360.).build();
        let toggle = gtk::ToggleButton::builder().icon_name("chat-message-new-symbolic").tooltip_text(tr("Kommentare", "Comments")).build();
        toggle.bind_property("active", &side, "show-sidebar").bidirectional().sync_create().build();
        header.pack_end(&toggle);
        let bars = adw::ToolbarView::builder().content(&side).build();
        bars.add_top_bar(&header);
        // Too narrow for both: the comments lie over the picture.
        let fits = adw::BreakpointBin::builder().width_request(360).height_request(200).child(&bars).build();
        let narrow = adw::Breakpoint::new(adw::BreakpointCondition::parse("max-width: 700sp").expect("valid"));
        narrow.add_setter(&side, "collapsed", Some(&true.to_value()));
        fits.add_breakpoint(narrow);
        let page = adw::NavigationPage::builder().child(&fits).title(tr("Foto", "Photo")).build();

        let viewer = Rc::new(Self { shown: shown.clone(), store: store.clone(), at: Cell::new(at), picture, faces, title, back, next, original: RefCell::default(), save, talk });
        viewer.talk.entry.connect_activate(glib::clone!(#[weak] viewer, move |_| viewer.say()));
        viewer.talk.send.connect_clicked(glib::clone!(#[weak] viewer, move |_| viewer.say()));
        viewer.back.connect_clicked(glib::clone!(#[weak] viewer, move |_| viewer.turn(-1)));
        viewer.next.connect_clicked(glib::clone!(#[weak] viewer, move |_| viewer.turn(1)));
        viewer.save.connect_clicked(glib::clone!(#[weak] viewer, move |_| { glib::spawn_future_local(async move { viewer.keep().await }); }));
        // What others say meanwhile appears by itself.
        glib::spawn_future_local({
            let viewer = Rc::downgrade(&viewer);
            async move {
                while let Some(viewer) = viewer.upgrade() {
                    viewer.listen().await;
                    drop(viewer);
                    glib::timeout_future_seconds(2).await;
                }
            }
        });
        let keys = gtk::EventControllerKey::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        // Holds the viewer for as long as its page lives.
        keys.connect_key_pressed(glib::clone!(#[strong] viewer, #[weak] bars, #[upgrade_or] glib::Propagation::Proceed, move |_, key, _, _| {
            let window = &viewer.shown.window;
            // While somebody writes, the arrows belong to the text.
            if viewer.talk.entry.has_focus() || viewer.talk.entry.focus_child().is_some() {
                return glib::Propagation::Proceed;
            }
            match key {
                gdk::Key::Left => viewer.turn(-1),
                gdk::Key::Right => viewer.turn(1),
                gdk::Key::F11 => {
                    window.set_fullscreened(!window.is_fullscreen());
                    bars.set_reveal_top_bars(!window.is_fullscreen());
                }
                gdk::Key::Escape if window.is_fullscreen() => {
                    window.unfullscreen();
                    bars.set_reveal_top_bars(true);
                }
                _ => return glib::Propagation::Proceed,
            }
            glib::Propagation::Stop
        }));
        page.add_controller(keys);
        let window = shown.window.clone();
        page.connect_hidden(move |_| window.unfullscreen());
        viewer.load();
        shown.pages.push(&page);
    }

    fn now(&self) -> Option<PictureView> {
        Some(copy(&self.store.item(self.at.get()).and_downcast::<glib::BoxedAnyObject>()?.borrow::<PictureView>()))
    }

    fn turn(self: &Rc<Self>, by: i32) {
        let to = self.at.get() as i32 + by;
        if (0..self.store.n_items() as i32).contains(&to) {
            self.at.set(to as u32);
            self.load();
        }
    }

    fn load(self: &Rc<Self>) {
        let Some(picture) = self.now() else { return };
        self.title.set_title(&day(picture.taken));
        self.title.set_subtitle(&picture.by);
        self.picture.set_alternative_text(Some(&format!("{}, {}", day(picture.taken), picture.by)));
        self.back.set_visible(self.at.get() > 0);
        self.next.set_visible(self.at.get() + 1 < self.store.n_items());
        glib::spawn_future_local({
            let viewer = self.clone();
            async move { viewer.listen().await }
        });
        self.original.replace(None);
        self.save.set_sensitive(false);
        self.faces.set_visible_child_name("wait");
        let viewer = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            loop {
                let Some(core) = viewer.upgrade().map(|v| v.shown.core.clone()) else { return };
                let bytes = core.original(&picture).await;
                // Somebody turned the page meanwhile.
                let Some(viewer) = viewer.upgrade().filter(|v| v.now().is_some_and(|p| p.id == picture.id)) else { return };
                let Some(bytes) = bytes else {
                    drop(viewer);
                    glib::timeout_future_seconds(1).await;
                    continue;
                };
                viewer.original.replace(Some(bytes.clone()));
                viewer.save.set_sensitive(true);
                let painted = paint(bytes).await;
                if viewer.now().is_some_and(|p| p.id == picture.id) {
                    viewer.picture.set_paintable(painted.as_ref());
                    viewer.faces.set_visible_child_name(if painted.is_some() { "picture" } else { "other" });
                }
                return;
            }
        });
    }

    async fn listen(&self) {
        let Some(id) = self.now().map(|p| p.id) else { return };
        let Ok(comments) = self.shown.core.run(move |a| Ok(a.comments(id))).await else { return };
        if self.now().is_some_and(|p| p.id == id) {
            self.talk.show(id, &comments);
        }
    }

    fn say(self: &Rc<Self>) {
        let (Some(id), text) = (self.now().map(|p| p.id), self.talk.entry.text().trim().to_string()) else { return };
        if text.is_empty() {
            return;
        }
        self.talk.entry.set_text("");
        let viewer = self.clone();
        glib::spawn_future_local(async move {
            let said = text.clone();
            if viewer.shown.tell(viewer.shown.core.run(move |a| a.comment(id, said, None)).await).is_none() {
                viewer.talk.entry.set_text(&text);
            }
            viewer.listen().await;
        });
    }

    async fn keep(&self) {
        let (Some(bytes), Some(picture)) = (self.original.borrow().clone(), self.now()) else { return };
        let end = match picture.mime.as_str() { "image/jpeg" => "jpg", other => other.split('/').next_back().unwrap_or("bin") };
        let name = glib::DateTime::from_unix_utc(picture.taken).and_then(|t| t.format("%Y-%m-%d %H.%M.%S")).unwrap_or_default();
        let Ok(file) = gtk::FileDialog::builder().initial_name(format!("{name}.{end}")).build().save_future(Some(&self.shown.window)).await else { return };
        let done = file.replace_contents_future(bytes, None, false, gio::FileCreateFlags::NONE).await;
        self.shown.toasts.add_toast(adw::Toast::new(&done.map_or_else(|(_, e)| e.to_string(), |_| tr("Original gespeichert", "Original saved"))));
    }
}

pub struct Albums {
    faces: gtk::Stack,
    flow: gtk::FlowBox,
    /// What is shown now; drawn anew only if it changes.
    now: RefCell<Vec<(i64, String, Option<i64>, usize)>>,
}

impl Albums {
    pub fn new() -> Self {
        let flow = gtk::FlowBox::builder().selection_mode(gtk::SelectionMode::None).homogeneous(true).min_children_per_line(2).max_children_per_line(6)
            .column_spacing(12).row_spacing(18).margin_top(18).margin_bottom(18).margin_start(12).margin_end(12).valign(gtk::Align::Start).build();
        let clamp = adw::Clamp::builder().maximum_size(1200).child(&flow).build();
        let faces = gtk::Stack::new();
        faces.add_named(&adw::StatusPage::builder().icon_name("folder-symbolic").title(tr("Noch kein Album", "No Albums Yet")).build(), Some("empty"));
        faces.add_named(&gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::Never).child(&clamp).build(), Some("all"));
        Self { faces, flow, now: RefCell::default() }
    }

    pub fn widget(&self) -> &gtk::Stack {
        &self.faces
    }

    pub fn show(&self, shown: &Rc<Shown>, view: &View) {
        let all: Vec<_> = view.albums.iter().filter(|a| a.deleted.is_none() && matches!(a.place, Whereabouts::Here)).filter_map(|a| {
            let inside = pictures(view, Some(a.id));
            let title = a.year.map_or_else(|| a.title.clone(), |y| y.to_string());
            (!inside.is_empty() || a.year.is_none()).then(|| (a.id, title, a.cover.or(inside.first().map(|p| p.id)), inside.len()))
        }).collect();
        self.faces.set_visible_child_name(if all.is_empty() { "empty" } else { "all" });
        if *self.now.borrow() == all {
            return;
        }
        self.flow.remove_all();
        for (id, title, cover, count) in &all {
            let tile = Tile::new();
            if let Some(cover) = cover {
                tile.show(&shown.core, *cover);
            }
            let name = gtk::Label::builder().label(title).xalign(0.).ellipsize(gtk::pango::EllipsizeMode::End).margin_top(6).build();
            name.add_css_class("heading");
            let many = gtk::Label::builder().label(format!("{count} {}", if *count == 1 { tr("Bild", "picture") } else { tr("Bilder", "pictures") })).xalign(0.).build();
            many.add_css_class("dimmed");
            many.add_css_class("caption");
            let whole = gtk::Box::new(gtk::Orientation::Vertical, 0);
            whole.append(&tile);
            whole.append(&name);
            whole.append(&many);
            let button = gtk::Button::builder().child(&whole).build();
            button.add_css_class("flat");
            let (id, title) = (*id, title.clone());
            button.connect_clicked(glib::clone!(#[weak] shown, move |_| {
                let Some(view) = shown.view.borrow().clone() else { return };
                let inside = Rc::new(Gallery::new());
                inside.show(&shown, &view, Some(id));
                let bars = adw::ToolbarView::builder().content(inside.widget()).build();
                let top = adw::HeaderBar::new();
                top.pack_end(&gtk::Button::builder().icon_name("list-add-symbolic").tooltip_text(tr("Bilder in dieses Album legen", "Add Pictures to This Album")).action_name("win.add").build());
                bars.add_top_bar(&top);
                let page = adw::NavigationPage::builder().child(&bars).title(&title).build();
                page.connect_shown(glib::clone!(#[weak] shown, move |_| shown.into.set(Some(id))));
                page.connect_hiding(glib::clone!(#[weak] shown, move |_| shown.into.set(None)));
                shown.open.replace(Some((id, inside)));
                shown.pages.push(&page);
            }));
            self.flow.append(&button);
        }
        self.now.replace(all);
    }
}

pub fn new_album(shown: &Rc<Shown>) {
    let (dialog, group, done) = crate::start::form(&tr("Neues Album", "New Album"), &tr("Anlegen", "Create"));
    let title = adw::EntryRow::builder().title(tr("Name", "Name")).activates_default(true).build();
    group.add(&title);
    title.connect_changed(glib::clone!(#[weak] done, move |t| done.set_sensitive(!t.text().trim().is_empty())));
    done.connect_clicked(glib::clone!(#[strong] shown, #[weak] dialog, #[weak] title, move |done| {
        done.set_sensitive(false);
        let name = title.text().trim().to_string();
        glib::spawn_future_local(glib::clone!(#[strong] shown, #[strong] dialog, async move {
            shown.tell(shown.core.run(move |a| a.new_album(name)).await);
            shown.refresh().await;
            dialog.close();
        }));
    }));
    dialog.set_focus(Some(&title));
    dialog.present(Some(&shown.window));
}

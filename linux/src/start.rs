//! Before the family there is only the way into it.

use crate::window::Shown;
use crate::{core, tr};
use adw::prelude::*;
use family_album_node::{read_ticket, Where};
use gtk::{gio, glib};
use std::cell::RefCell;
use std::rc::Rc;

pub struct Start {
    view: adw::ToolbarView,
    page: adw::StatusPage,
    found: gtk::Button,
    join: gtk::Button,
    cancel: gtk::Button,
}

fn pill(title: &str, class: &str) -> gtk::Button {
    let button = gtk::Button::builder().label(title).halign(gtk::Align::Center).width_request(220).build();
    button.add_css_class("pill");
    if !class.is_empty() {
        button.add_css_class(class);
    }
    button
}

impl Start {
    pub fn new() -> Self {
        let (found, join, cancel) = (pill(&tr("Familie gründen", "Start a Family"), "suggested-action"), pill(&tr("Beitreten", "Join"), ""), pill(&tr("Abbrechen", "Cancel"), ""));
        let buttons = gtk::Box::new(gtk::Orientation::Vertical, 12);
        [&found, &join, &cancel].iter().for_each(|b| buttons.append(*b));
        let page = adw::StatusPage::builder().child(&buttons).build();
        let view = adw::ToolbarView::builder().content(&page).build();
        view.add_top_bar(&adw::HeaderBar::builder().show_title(false).build());
        Self { view, page, found, join, cancel }
    }

    pub fn widget(&self) -> &adw::ToolbarView {
        &self.view
    }

    pub fn show(&self, place: &Where) {
        let (icon, title, why) = match place {
            Where::Waiting { spent: true, family, .. } => ("dialog-warning-symbolic", tr("Einladung nicht mehr gültig", "Invitation No Longer Valid"), tr("Sie ist schon benutzt oder abgelaufen. Bitte in «{}» um eine neue.", "It was already used or is too old. Ask in “{}” for a new one.").replace("{}", family)),
            Where::Waiting { own: true, .. } => ("phone-symbolic", tr("Fast dabei", "Almost There"), tr("Bestätige dieses Gerät auf deinem anderen.", "Confirm this device on your other one.")),
            Where::Waiting { family, .. } => ("system-users-symbolic", tr("Fast dabei", "Almost There"), tr("Ein Admin von «{}» muss dich noch bestätigen.", "An admin of “{}” still has to confirm you.").replace("{}", family)),
            _ => (crate::ID, "Leporello".into(), tr("Eure Fotos, nur auf euren Geräten.", "Your photos, only on your devices.")),
        };
        self.page.set_icon_name(Some(icon));
        self.page.set_title(&title);
        self.page.set_description(Some(&glib::markup_escape_text(&why)));
        let waiting = matches!(place, Where::Waiting { .. });
        self.found.set_visible(!waiting);
        self.join.set_visible(!waiting);
        self.cancel.set_visible(waiting);
    }

    pub fn connect(&self, shown: &Rc<Shown>) {
        self.found.connect_clicked(glib::clone!(#[strong] shown, move |_| found(&shown)));
        self.join.connect_clicked(glib::clone!(#[strong] shown, move |_| join(&shown)));
        self.cancel.connect_clicked(glib::clone!(#[strong] shown, move |_| {
            glib::spawn_future_local(glib::clone!(#[strong] shown, async move {
                let id = shown.view.borrow().as_ref().map_or(0, |v| v.id);
                shown.tell(shown.core.run(move |a| a.forget(id)).await);
                shown.refresh().await;
            }));
        }));
    }
}

/// One's own picture with what changes it, as GNOME shows it for users.
#[derive(Clone)]
pub struct Portrait {
    group: adw::PreferencesGroup,
    avatar: adw::Avatar,
    remove: gtk::Button,
    /// What was chosen; empty takes the old one away.
    chosen: Rc<RefCell<Option<Vec<u8>>>>,
}

impl Portrait {
    pub fn new(shown: &Rc<Shown>, name: &adw::EntryRow, now: Option<gtk::gdk::Texture>) -> Self {
        let avatar = adw::Avatar::new(112, Some(&name.text()), true);
        name.bind_property("text", &avatar, "text").build();
        let button = |icon: &str, tip: String, at: gtk::Align| {
            let button = gtk::Button::builder().icon_name(icon).tooltip_text(tip).halign(gtk::Align::End).valign(at).build();
            button.add_css_class("circular");
            button.add_css_class("portrait");
            button
        };
        let choose = button("document-edit-symbolic", tr("Bild von dir wählen", "Choose a Picture of Yourself"), gtk::Align::End);
        let remove = button("user-trash-symbolic", tr("Bild entfernen", "Remove Picture"), gtk::Align::Start);
        let over = gtk::Overlay::builder().child(&avatar).halign(gtk::Align::Center).build();
        over.add_overlay(&choose);
        over.add_overlay(&remove);
        let group = adw::PreferencesGroup::new();
        group.add(&over);
        let it = Self { group, avatar, remove, chosen: Rc::default() };
        it.show(now.as_ref());
        it.remove.connect_clicked(glib::clone!(#[strong] it, move |_| {
            it.chosen.replace(Some(vec![]));
            it.show(None);
        }));
        choose.connect_clicked(glib::clone!(#[strong] it, #[strong] shown, move |_| {
            glib::spawn_future_local(glib::clone!(#[strong] it, #[strong] shown, async move {
                let filter = gtk::FileFilter::new();
                filter.add_mime_type("image/*");
                let Ok(file) = gtk::FileDialog::builder().title(tr("Bild von dir wählen", "Choose a Picture of Yourself")).default_filter(&filter).build().open_future(Some(&shown.window)).await else { return };
                let Some(file) = file.path() else { return };
                match gio::spawn_blocking(move || core::face_of(&file)).await {
                    Ok(Some(face)) => {
                        it.show(core::face_texture(&face).as_ref());
                        it.chosen.replace(Some(face));
                    }
                    _ => { shown.tell::<()>(Err(tr("Dieses Bild lässt sich nicht lesen.", "This picture cannot be read."))); }
                }
            }));
        }));
        it
    }

    fn show(&self, picture: Option<&gtk::gdk::Texture>) {
        self.avatar.set_custom_image(picture);
        self.remove.set_visible(picture.is_some());
    }

    pub fn chosen(&self) -> Option<Vec<u8>> {
        self.chosen.borrow().clone()
    }
}

/// A dialog with one group of rows and one button in its header that completes it.
pub fn form(title: &str, done: &str) -> (adw::Dialog, adw::PreferencesGroup, gtk::Button) {
    form_below(title, done, None)
}

pub fn form_below(title: &str, done: &str, portrait: Option<&Portrait>) -> (adw::Dialog, adw::PreferencesGroup, gtk::Button) {
    let group = adw::PreferencesGroup::new();
    let page = adw::PreferencesPage::new();
    if let Some(portrait) = portrait {
        page.add(&portrait.group);
    }
    page.add(&group);
    let header = adw::HeaderBar::builder().show_start_title_buttons(false).show_end_title_buttons(false).build();
    let (cancel, done) = (gtk::Button::with_label(&tr("Abbrechen", "Cancel")), gtk::Button::with_label(done));
    done.add_css_class("suggested-action");
    done.set_sensitive(false);
    header.pack_start(&cancel);
    header.pack_end(&done);
    let view = adw::ToolbarView::builder().content(&page).build();
    view.add_top_bar(&header);
    let dialog = adw::Dialog::builder().title(title).content_width(420).child(&view).default_widget(&done).build();
    cancel.connect_clicked(glib::clone!(#[weak] dialog, move |_| { dialog.close(); }));
    (dialog, group, done)
}

fn own_name() -> String {
    let name = glib::real_name().to_string_lossy().into_owned();
    if name == "Unknown" { String::new() } else { name.split(' ').next().unwrap_or_default().into() }
}

pub fn found(shown: &Rc<Shown>) {
    let me = adw::EntryRow::builder().title(tr("Dein Name", "Your Name")).text(own_name()).activates_default(true).build();
    let portrait = Portrait::new(shown, &me, None);
    let (dialog, group, done) = form_below(&tr("Familie gründen", "Start a Family"), &tr("Gründen", "Start"), Some(&portrait));
    let family = adw::EntryRow::builder().title(tr("Name der Familie oder Gruppe", "Name of the Family or Group")).activates_default(true).build();
    group.add(&me);
    group.add(&family);
    dialog.set_focus(Some(if me.text().is_empty() { &me } else { &family }));
    let check = glib::clone!(#[weak] me, #[weak] family, #[weak] done, move |_: &adw::EntryRow| done.set_sensitive(!me.text().trim().is_empty() && !family.text().trim().is_empty()));
    me.connect_changed(check.clone());
    family.connect_changed(check);
    done.connect_clicked(glib::clone!(#[strong] shown, #[weak] dialog, move |done| {
        done.set_sensitive(false);
        let (me, family) = (me.text().trim().to_string(), family.text().trim().to_string());
        let face = portrait.chosen().filter(|f| !f.is_empty());
        glib::spawn_future_local(glib::clone!(#[strong] shown, #[strong] dialog, async move {
            shown.tell(shown.core.run(move |a| a.found(me, family, face)).await);
            shown.refresh().await;
            dialog.close();
        }));
    }));
    dialog.present(Some(&shown.window));
}

pub fn join(shown: &Rc<Shown>) {
    let me = adw::EntryRow::builder().title(tr("Dein Name", "Your Name")).text(own_name()).activates_default(true).build();
    let portrait = Portrait::new(shown, &me, None);
    let (dialog, group, done) = form_below(&tr("Beitreten", "Join"), &tr("Beitreten", "Join"), Some(&portrait));
    group.set_description(Some(&tr("Scanne den Code der Einladung, öffne ein Bild davon oder füge sie als Text ein.", "Scan the code of the invitation, open a picture of it or paste it as text.")));
    let code = adw::EntryRow::builder().title(tr("Einladung", "Invitation")).activates_default(true).build();
    let open = gtk::Button::builder().icon_name("document-open-symbolic").tooltip_text(tr("Bild öffnen", "Open Picture")).valign(gtk::Align::Center).build();
    open.add_css_class("flat");
    code.add_suffix(&open);
    let scan = adw::ButtonRow::builder().title(tr("Mit der Kamera scannen", "Scan with the Camera")).start_icon_name("camera-photo-symbolic").visible(false).build();
    group.add(&scan);
    scan.connect_activated(glib::clone!(#[strong] shown, #[weak] code, move |_| {
        glib::spawn_future_local(glib::clone!(#[strong] shown, #[strong] code, async move {
            if let Some(text) = crate::code::scan(&shown).await {
                code.set_text(&text);
            }
        }));
    }));
    group.add(&code);
    dialog.set_focus(Some(&code));
    group.add(&me);
    let mine = portrait.group.clone();
    let check = glib::clone!(#[weak] me, #[weak] code, #[weak] done, #[weak] group, #[weak] mine, move |_: &adw::EntryRow| {
        let ticket = read_ticket(code.text().trim().to_string());
        // For a further device of the same person the name is known.
        me.set_visible(!ticket.as_ref().is_some_and(|t| t.own));
        mine.set_visible(me.is_visible());
        if let Some(t) = &ticket {
            group.set_description(Some(&glib::markup_escape_text(&tr("{} lädt dich zu «{}» ein.", "{} invites you to “{}”.").replacen("{}", &t.invited_by, 1).replacen("{}", &t.family, 1))));
        }
        if ticket.is_some() || code.text().is_empty() { code.remove_css_class("error") } else { code.add_css_class("error") }
        done.set_sensitive(ticket.is_some_and(|t| t.own || !me.text().trim().is_empty()));
    });
    code.connect_changed(check.clone());
    me.connect_changed(check);
    open.connect_clicked(glib::clone!(#[strong] shown, #[weak] code, move |_| {
        glib::spawn_future_local(glib::clone!(#[strong] shown, #[strong] code, async move {
            let Ok(file) = gtk::FileDialog::new().open_future(Some(&shown.window)).await else { return };
            let Some(file) = file.path() else { return };
            match gio::spawn_blocking(move || core::code_in(&file)).await {
                Ok(Some(text)) => code.set_text(&text),
                _ => { shown.tell::<()>(Err(tr("In diesem Bild ist kein Code.", "There is no code in this picture."))); }
            }
        }));
    }));
    done.connect_clicked(glib::clone!(#[strong] shown, #[weak] dialog, #[weak] code, #[weak] me, move |done| {
        done.set_sensitive(false);
        let (code, mut me) = (code.text().trim().to_string(), me.text().trim().to_string());
        let own = read_ticket(code.clone()).is_some_and(|t| t.own);
        let face = portrait.chosen().filter(|f| !f.is_empty() && !own);
        if own {
            // The person is known; what they are asked about is the device.
            me = glib::host_name().to_string();
        }
        glib::spawn_future_local(glib::clone!(#[strong] shown, #[strong] dialog, async move {
            let asked = shown.tell(shown.core.run(move |a| a.join(code, me, face)).await).is_some();
            shown.refresh().await;
            if asked && shown.view.borrow().as_ref().is_some_and(|v| matches!(v.place, Where::Inside) && v.families.iter().any(|f| f.waiting)) {
                shown.toasts.add_toast(adw::Toast::new(&if own { tr("Bestätige dieses Gerät auf deinem anderen.", "Confirm this device on your other one.") } else { tr("Ein Admin muss dich noch bestätigen.", "An admin still has to confirm you.") }));
            }
            dialog.close();
        }));
    }));
    // Known before it opens, so that it gets the right height.
    glib::spawn_future_local(glib::clone!(#[strong] shown, async move {
        scan.set_visible(crate::code::has_camera().await);
        dialog.present(Some(&shown.window));
    }));
}

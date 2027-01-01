//! Who is in the family, and who comes in.

use crate::tr;
use crate::window::Shown;
use adw::prelude::*;
use family_album_node::{RoleView, View};
use gtk::{gdk, glib};
use std::cell::RefCell;
use std::rc::Rc;

pub struct People {
    page: adw::PreferencesPage,
    groups: RefCell<Vec<adw::PreferencesGroup>>,
    invite: adw::ButtonRow,
    /// What is shown now; drawn anew only if it changes, so that nobody loses their place.
    now: RefCell<String>,
}

impl People {
    pub fn new() -> Self {
        Self { page: adw::PreferencesPage::new(), groups: RefCell::default(), invite: adw::ButtonRow::builder().title(tr("Einladen", "Invite")).start_icon_name("contact-new-symbolic").build(), now: RefCell::default() }
    }

    pub fn widget(&self) -> &adw::PreferencesPage {
        &self.page
    }

    pub fn connect(&self, shown: &Rc<Shown>) {
        self.invite.connect_activated(glib::clone!(#[strong] shown, move |_| {
            glib::spawn_future_local(glib::clone!(#[strong] shown, async move {
                if let Some(code) = shown.tell(shown.core.run(|a| a.invite(false)).await) {
                    invitation(&shown, code);
                }
            }));
        }));
    }

    pub fn show(&self, shown: &Rc<Shown>, view: &View) {
        let people = view.people.iter().map(|p| format!("{}{}{}{}{}{}", p.id, p.name, p.missing, p.online, p.busy, matches!(p.role, RoleView::Admin) as u8 + 2 * matches!(p.role, RoleView::Head) as u8));
        let now = people.chain(view.asking.iter().map(|a| format!("?{}", a.id))).chain([view.family.clone()]).collect::<Vec<_>>().join("\n");
        if self.now.replace(now.clone()) == now {
            return;
        }
        for group in self.groups.take() {
            if self.invite.is_ancestor(&group) {
                group.remove(&self.invite);
            }
            self.page.remove(&group);
        }
        let mut groups = vec![];
        if !view.asking.is_empty() {
            let group = adw::PreferencesGroup::builder().title(tr("Wollen dazu", "Want to Join")).build();
            for asking in &view.asking {
                let row = adw::ActionRow::builder().title(glib::markup_escape_text(&asking.name)).subtitle(glib::markup_escape_text(&tr("Eingeladen von {}", "Invited by {}").replace("{}", &asking.invited_by))).activatable(true).build();
                row.add_prefix(&adw::Avatar::new(40, Some(&asking.name), true));
                row.add_suffix(&gtk::Image::from_icon_name("go-next-symbolic"));
                let (id, name, by) = (asking.id, asking.name.clone(), asking.invited_by.clone());
                row.connect_activated(glib::clone!(#[weak] shown, move |_| let_in(&shown, id, &name, &by)));
                group.add(&row);
            }
            groups.push(group);
        }
        let group = adw::PreferencesGroup::builder().title(glib::markup_escape_text(&view.family)).build();
        for person in &view.people {
            let me = person.id == view.me;
            let role = match person.role {
                RoleView::Head => Some(tr("Haupt-Admin", "Head Admin")),
                RoleView::Admin => Some("Admin".into()),
                RoleView::Member => None,
            };
            let state = match person.missing {
                _ if person.busy => tr("Bilder unterwegs", "Exchanging pictures"),
                0 => tr("Alles da", "Has everything"),
                1 => tr("1 Bild fehlt noch", "1 picture to go"),
                n => tr("{} Bilder fehlen noch", "{} pictures to go").replace("{}", &n.to_string()),
            };
            let name = if me { format!("{} ({})", person.name, tr("du", "you")) } else { person.name.clone() };
            let about: Vec<String> = role.into_iter().chain([state]).collect();
            let row = adw::ActionRow::builder().title(glib::markup_escape_text(&name)).subtitle(about.join(" · ")).build();
            row.add_prefix(&adw::Avatar::new(40, Some(&person.name), true));
            if person.online {
                let dot = gtk::Label::new(Some(&tr("Online", "Online")));
                dot.add_css_class("success");
                dot.add_css_class("caption");
                row.add_suffix(&dot);
            }
            group.add(&row);
        }
        groups.push(group);
        let last = adw::PreferencesGroup::new();
        last.add(&self.invite);
        groups.push(last);
        groups.iter().for_each(|g| self.page.add(g));
        self.groups.replace(groups);
    }
}

/// Nobody comes in without a person having looked at the name.
pub fn let_in(shown: &Rc<Shown>, id: i64, name: &str, by: &str) {
    let dialog = adw::AlertDialog::new(
        Some(&tr("{} dazulassen?", "Let {} In?").replace("{}", name)),
        Some(&tr("Eingeladen von {1}. {0} sieht danach alle Fotos der Familie.", "Invited by {1}. {0} will then see all photos of the family.").replace("{0}", name).replace("{1}", by)),
    );
    dialog.add_responses(&[("later", &tr("Später", "Later")), ("no", &tr("Ablehnen", "Decline")), ("yes", &tr("Dazulassen", "Let In"))]);
    dialog.set_response_appearance("no", adw::ResponseAppearance::Destructive);
    dialog.set_response_appearance("yes", adw::ResponseAppearance::Suggested);
    dialog.set_close_response("later");
    glib::spawn_future_local(glib::clone!(#[strong] shown, async move {
        let answer = dialog.choose_future(Some(&shown.window)).await;
        match answer.as_str() {
            "yes" => { shown.tell(shown.core.run(move |a| a.confirm(id)).await); }
            "no" => { shown.tell(shown.core.run(move |a| a.decline(id)).await); }
            _ => return,
        }
        shown.refresh().await;
    }));
}

/// The code to scan, or to hand on as text to a computer without a camera.
fn invitation(shown: &Rc<Shown>, code: String) {
    let Ok(qr) = qrcode::QrCode::with_error_correction_level(&code, qrcode::EcLevel::Q) else { return };
    let (side, edge) = (qr.width(), 4);
    let full = side + 2 * edge;
    let dots = qr.to_colors();
    let pixels: Vec<u8> = (0..full * full).flat_map(|i| {
        let (x, y) = ((i % full).wrapping_sub(edge), (i / full).wrapping_sub(edge));
        let dark = x < side && y < side && dots[y * side + x] == qrcode::Color::Dark;
        [if dark { 0x1e } else { 0xff }; 3]
    }).collect();
    let texture = gdk::MemoryTexture::new(full as i32, full as i32, gdk::MemoryFormat::R8g8b8, &glib::Bytes::from_owned(pixels), full * 3);
    let paper = gtk::Snapshot::new();
    paper.append_scaled_texture(&texture, gtk::gsk::ScalingFilter::Nearest, &gtk::graphene::Rect::new(0., 0., 320., 320.));
    let picture = gtk::Picture::builder().width_request(320).height_request(320).can_shrink(true).overflow(gtk::Overflow::Hidden).halign(gtk::Align::Center).alternative_text(tr("Code der Einladung", "Code of the invitation")).build();
    picture.set_paintable(paper.to_paintable(None).as_ref());
    picture.add_css_class("card");
    let copy = gtk::Button::builder().label(tr("Als Text kopieren", "Copy as Text")).halign(gtk::Align::Center).build();
    copy.add_css_class("pill");
    let what = gtk::Label::builder().label(tr("Mit Leporello auf dem anderen Gerät scannen. Die Einladung gilt für eine Person, und du bestätigst sie danach.", "Scan it with Leporello on the other device. The invitation is for one person, and you confirm them afterwards.")).wrap(true).justify(gtk::Justification::Center).build();
    let whole = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(18).margin_start(24).margin_end(24).margin_top(6).margin_bottom(24).build();
    whole.append(&picture);
    whole.append(&what);
    whole.append(&copy);
    let bars = adw::ToolbarView::builder().content(&whole).build();
    bars.add_top_bar(&adw::HeaderBar::new());
    let dialog = adw::Dialog::builder().title(tr("Einladung", "Invitation")).content_width(400).child(&bars).build();
    let toasts = shown.toasts.clone();
    copy.connect_clicked(glib::clone!(#[weak] dialog, move |button| {
        button.clipboard().set_text(&code);
        toasts.add_toast(adw::Toast::new(&tr("Einladung kopiert", "Invitation copied")));
        dialog.close();
    }));
    dialog.present(Some(&shown.window));
}

//! Leporello for GNOME.

mod core;
mod gallery;
mod people;
mod start;
mod window;

use adw::prelude::*;
use gtk::{gio, glib};

pub const ID: &str = "io.github.amadeus_shift.leporello";

/// German or English, as the desktop is set.
pub fn tr(de: &str, en: &str) -> String {
    let german = glib::language_names().iter().find(|l| *l == "C" || l.len() >= 2).is_some_and(|l| l.starts_with("de"));
    if german { de } else { en }.into()
}

fn main() -> glib::ExitCode {
    let app = adw::Application::builder().application_id(ID).build();
    app.connect_startup(|app| {
        let quit = gio::ActionEntry::builder("quit").activate(|app: &adw::Application, _, _| app.quit()).build();
        let about = gio::ActionEntry::builder("about").activate(|app: &adw::Application, _, _| about(app)).build();
        app.add_action_entries([quit, about]);
        app.set_accels_for_action("app.quit", &["<Control>q"]);
        app.set_accels_for_action("win.add", &["<Control>o"]);
        app.set_accels_for_action("win.album", &["<Control>n"]);
        app.set_accels_for_action("win.shortcuts", &["<Control>question"]);
        app.set_accels_for_action("window.close", &["<Control>w"]);
    });
    app.connect_activate(|app| match app.active_window() {
        Some(window) => window.present(),
        None => window::open(app),
    });
    app.run()
}

fn about(app: &adw::Application) {
    adw::AboutDialog::builder()
        .application_name("Leporello")
        .application_icon(ID)
        .version(env!("CARGO_PKG_VERSION"))
        .comments(tr("Eure Fotos, nur auf euren Geräten.", "Your photos, only on your devices."))
        .website("https://github.com/amadeus-shift/leporello")
        .issue_url("https://github.com/amadeus-shift/leporello/issues")
        .developer_name("amadeus-shift")
        .license_type(gtk::License::Gpl30Only)
        .build()
        .present(app.active_window().as_ref());
}

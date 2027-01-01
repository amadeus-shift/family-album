//! Running without a window: from the moment of logging in, and sparing with data.

use crate::{tr, ID};
use adw::prelude::*;
use gtk::{gio, glib};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

/// Started by the desktop at login: nobody asked for a window.
pub static QUIET: AtomicBool = AtomicBool::new(false);

pub fn quiet() -> bool {
    QUIET.load(Ordering::Relaxed)
}

/// Only the installed app starts by itself, not one that is being tried out.
fn installed() -> bool {
    std::env::var("FLATPAK_ID").is_ok_and(|id| id == ID)
}

fn note() -> PathBuf {
    glib::user_data_dir().join("leporello-at-login")
}

/// None until it was decided.
fn wanted() -> Option<bool> {
    std::fs::read_to_string(note()).ok().map(|s| s.trim() == "yes")
}

async fn portal(on: bool) -> Result<(), glib::Error> {
    let bus = gio::bus_get_future(gio::BusType::Session).await?;
    let options = glib::VariantDict::new(None);
    options.insert("reason", tr("Neue Bilder der Familie empfangen", "Receive new pictures of the family"));
    options.insert("autostart", on);
    options.insert("commandline", vec!["leporello".to_string(), "--background".to_string()]);
    let call = glib::Variant::tuple_from_iter(["".to_variant(), options.end()]);
    bus.call_future(Some("org.freedesktop.portal.Desktop"), "/org/freedesktop/portal/desktop", "org.freedesktop.portal.Background", "RequestBackground", Some(&call), None, gio::DBusCallFlags::NONE, -1).await.map(|_| ())
}

/// For desktops without that portal.
fn by_hand(on: bool) -> std::io::Result<()> {
    let dir = glib::home_dir().join(".config/autostart");
    let file = dir.join(format!("{ID}.desktop"));
    if !on {
        return if file.exists() { std::fs::remove_file(file) } else { Ok(()) };
    }
    std::fs::create_dir_all(&dir)?;
    std::fs::write(file, format!("[Desktop Entry]\nType=Application\nName=Leporello\nIcon={ID}\nExec=flatpak run --command=leporello {ID} --background\nX-Flatpak={ID}\n"))
}

async fn set(on: bool) -> bool {
    let done = match portal(on).await {
        Ok(()) => true,
        Err(_) => by_hand(on).is_ok(),
    };
    done && std::fs::write(note(), if on { "yes" } else { "no" }).is_ok()
}

/// The switch in the menu.
pub fn action() -> gio::SimpleAction {
    let action = gio::SimpleAction::new_stateful("at-login", None, &wanted().unwrap_or(false).to_variant());
    action.set_enabled(installed());
    action.connect_activate(|action, _| {
        let on = !action.state().and_then(|s| s.get::<bool>()).unwrap_or(false);
        glib::spawn_future_local(glib::clone!(#[weak] action, async move {
            if set(on).await {
                action.set_state(&on.to_variant());
            }
        }));
    });
    action
}

/// Whoever joins a family wants its pictures: on from then, and said once. True if it was switched on now.
pub async fn first(action: &gio::SimpleAction) -> bool {
    let now = installed() && wanted().is_none() && set(true).await;
    if now {
        action.set_state(&true.to_variant());
    }
    now
}

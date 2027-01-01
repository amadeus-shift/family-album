//! The code of an invitation: drawn as on the phone, and read with the camera.

use crate::core::Result;
use crate::tr;
use crate::window::Shown;
use adw::prelude::*;
use gst::prelude::*;
use gtk::{gdk, gio, glib, graphene, gsk};
use std::cell::RefCell;
use std::os::fd::{AsRawFd, OwnedFd};
use std::rc::Rc;

/// Cells across the free middle, as on the phone.
const HOLE: f32 = 19.;
const SIDE: f32 = 320.;

fn mix(a: gdk::RGBA, b: gdk::RGBA, much: f32) -> gdk::RGBA {
    let m = |a: f32, b: f32| a + (b - a) * much;
    gdk::RGBA::new(m(a.red(), b.red()), m(a.green(), b.green()), m(a.blue(), b.blue()), 1.)
}

/// Round dots in the accent colour with the inviting person in the middle. Dark on light in both styles,
/// which cameras need. A quarter of the code may be covered, the middle takes far less.
fn draw(qr: &qrcode::QrCode, name: &str, grown: f32, near: &gtk::Widget) -> Option<gdk::Paintable> {
    let accent = adw::StyleManager::default().accent_color().to_standalone_rgba(false);
    let (ink, eye, paper) = (mix(accent, gdk::RGBA::BLACK, 0.45), mix(accent, gdk::RGBA::BLACK, 0.15), mix(accent, gdk::RGBA::WHITE, 0.84));
    let (n, dots) = (qr.width(), qr.to_colors());
    let edge = 20.;
    let cell = (SIDE - 2. * edge) / n as f32;
    let middle = (n - 1) as f32 / 2.;
    let snapshot = gtk::Snapshot::new();
    snapshot.append_color(&paper, &graphene::Rect::new(0., 0., SIDE, SIDE));
    let path = gsk::PathBuilder::new();
    for (i, _) in dots.iter().enumerate().filter(|(_, c)| **c == qrcode::Color::Dark) {
        let (x, y) = (i % n, i / n);
        let far = (x as f32 - middle).hypot(y as f32 - middle);
        if (x < 7 && y < 7) || (x >= n - 7 && y < 7) || (x < 7 && y >= n - 7) || far < HOLE / 2. {
            continue;
        }
        // The dots pop up from the middle outwards.
        let size = ((grown * 1.4 - far / n as f32) / 0.4).clamp(0., 1.);
        if size > 0. {
            path.add_circle(&graphene::Point::new(edge + (x as f32 + 0.5) * cell, edge + (y as f32 + 0.5) * cell), cell * 0.47 * size);
        }
    }
    snapshot.append_fill(&path.to_path(), gsk::FillRule::Winding, &ink);
    for (x, y) in [(0, 0), (n - 7, 0), (0, n - 7)] {
        // A drop whose tip points to the middle.
        for (inset, colour, round) in [(0., &ink, 2.6), (1., &paper, 1.8), (2., &eye, 1.2)] {
            let (r, tip) = (graphene::Size::new(round * cell, round * cell), graphene::Size::new(0.4 * cell, 0.4 * cell));
            let wide = (7. - 2. * inset) * cell;
            let rect = graphene::Rect::new(edge + (x as f32 + inset) * cell, edge + (y as f32 + inset) * cell, wide, wide);
            let drop = gsk::RoundedRect::new(rect, r, if y > 0 { tip } else { r }, if x == 0 && y == 0 { tip } else { r }, if x > 0 { tip } else { r });
            let path = gsk::PathBuilder::new();
            path.add_rounded_rect(&drop);
            snapshot.append_fill(&path.to_path(), gsk::FillRule::Winding, colour);
        }
    }
    let face = gsk::PathBuilder::new();
    face.add_circle(&graphene::Point::new(SIDE / 2., SIDE / 2.), (HOLE / 2. - 1.) * cell * grown.clamp(0., 1.));
    snapshot.append_fill(&face.to_path(), gsk::FillRule::Winding, &eye);
    let initial = near.create_pango_layout(Some(&name.chars().next().unwrap_or(' ').to_uppercase().to_string()));
    initial.set_font_description(Some(&gtk::pango::FontDescription::from_string("Bold 20")));
    let (w, h) = initial.pixel_size();
    snapshot.translate(&graphene::Point::new((SIDE - w as f32) / 2., (SIDE - h as f32) / 2.));
    snapshot.append_layout(&initial, &paper);
    snapshot.to_paintable(Some(&graphene::Size::new(SIDE, SIDE)))
}

/// The code as a picture that grows into view.
pub fn picture(code: &str, name: &str) -> Option<gtk::Picture> {
    let qr = Rc::new(qrcode::QrCode::with_error_correction_level(code, qrcode::EcLevel::Q).ok()?);
    let picture = gtk::Picture::builder().width_request(SIDE as i32).height_request(SIDE as i32).can_shrink(true).overflow(gtk::Overflow::Hidden).halign(gtk::Align::Center).alternative_text(tr("Code der Einladung", "Code of the invitation")).build();
    picture.add_css_class("code");
    let name = name.to_string();
    picture.set_paintable(draw(&qr, &name, 0., picture.upcast_ref()).as_ref());
    picture.connect_map(move |picture| {
        let grow = adw::CallbackAnimationTarget::new(glib::clone!(#[weak] picture, #[strong] qr, #[strong] name, move |at| {
            picture.set_paintable(draw(&qr, &name, at as f32, picture.upcast_ref()).as_ref());
        }));
        let animation = adw::TimedAnimation::builder().widget(picture).value_from(0.).value_to(1.).duration(900).target(&grow).build();
        animation.set_easing(adw::Easing::EaseOutCubic);
        animation.play();
    });
    Some(picture)
}

const PORTAL: (&str, &str, &str) = ("org.freedesktop.portal.Desktop", "/org/freedesktop/portal/desktop", "org.freedesktop.portal.Camera");

/// For trying out without a camera.
fn stand_in() -> Option<String> {
    if cfg!(debug_assertions) { std::env::var("LEPORELLO_CAMERA").ok() } else { None }
}

pub async fn has_camera() -> bool {
    if stand_in().is_some() {
        return true;
    }
    let Ok(bus) = gio::bus_get_future(gio::BusType::Session).await else { return false };
    let ask = (PORTAL.2, "IsCameraPresent").to_variant();
    let answer = bus.call_future(Some(PORTAL.0), PORTAL.1, "org.freedesktop.DBus.Properties", "Get", Some(&ask), None, gio::DBusCallFlags::NONE, 500).await;
    answer.ok().and_then(|a| a.child_value(0).as_variant()).and_then(|v| v.get::<bool>()).unwrap_or(false)
}

/// The desktop asks the person, and only then hands out the camera. None if they said no.
async fn allowed() -> std::result::Result<Option<OwnedFd>, glib::Error> {
    let bus = gio::bus_get_future(gio::BusType::Session).await?;
    let token = format!("leporello{}", glib::random_int());
    let sender = bus.unique_name().unwrap_or_default().trim_start_matches(':').replace('.', "_");
    let request = format!("/org/freedesktop/portal/desktop/request/{sender}/{token}");
    let (answered, answer) = async_channel::bounded(1);
    let listening = bus.subscribe_to_signal(Some(PORTAL.0), Some("org.freedesktop.portal.Request"), Some("Response"), Some(&request), None, gio::DBusSignalFlags::NONE, move |signal| {
        let _ = answered.try_send(signal.parameters.child_value(0).get::<u32>() == Some(0));
    });
    let options = glib::VariantDict::new(None);
    options.insert("handle_token", token.as_str());
    bus.call_future(Some(PORTAL.0), PORTAL.1, PORTAL.2, "AccessCamera", Some(&glib::Variant::tuple_from_iter([options.end()])), None, gio::DBusCallFlags::NONE, -1).await?;
    let yes = answer.recv().await.unwrap_or(false);
    drop(listening);
    if !yes {
        return Ok(None);
    }
    let none = glib::Variant::tuple_from_iter([glib::VariantDict::new(None).end()]);
    let (handle, fds) = bus.call_with_unix_fd_list_future(Some(PORTAL.0), PORTAL.1, PORTAL.2, "OpenPipeWireRemote", Some(&none), None, gio::DBusCallFlags::NONE, -1, None::<&gio::UnixFDList>).await?;
    let index = handle.child_value(0).get::<glib::variant::Handle>().map_or(0, |h| h.0);
    fds.map(|f| f.get(index)).transpose()
}

/// A running camera. Goes off when dropped.
struct Camera {
    pipeline: gst::Pipeline,
    _watch: gst::bus::BusWatchGuard,
    _remote: Option<OwnedFd>,
}

impl Drop for Camera {
    fn drop(&mut self) {
        let _ = self.pipeline.set_state(gst::State::Null);
    }
}

impl Camera {
    fn start(remote: Option<OwnedFd>, screen: &gtk::Picture, found: async_channel::Sender<std::result::Result<String, String>>) -> Result<Self> {
        let text = |e: glib::Error| e.to_string();
        gst::init().map_err(text)?;
        let source = match (&remote, stand_in()) {
            // Without saying that it is about video, the desktop finds no camera.
            (Some(fd), _) => format!("pipewiresrc fd={} stream-properties=\"p,media.type=Video,media.category=Capture,media.role=Camera\" ! video/x-raw;image/jpeg", fd.as_raw_fd()),
            (None, Some(source)) => source,
            _ => return Err("no camera".into()),
        };
        // To oneself it looks like a mirror, the code is read as it is.
        let pipeline = gst::parse::launch(&format!(
            "{source} ! queue ! decodebin3 ! videoconvert ! tee name=t \
             t. ! queue leaky=downstream max-size-buffers=2 ! videoflip method=horizontal-flip ! videoconvert ! video/x-raw,format=BGRA ! gtk4paintablesink name=screen \
             t. ! queue leaky=downstream max-size-buffers=1 ! videoconvert ! video/x-raw,format=GRAY8 ! appsink name=reader max-buffers=1 drop=true"
        )).map_err(text)?.downcast::<gst::Pipeline>().map_err(|_| "no pipeline")?;
        let sink = pipeline.by_name("screen").ok_or("no screen")?;
        screen.set_paintable(Some(&sink.property::<gdk::Paintable>("paintable")));
        let reader = pipeline.by_name("reader").and_downcast::<gst_app::AppSink>().ok_or("no reader")?;
        let broken = found.clone();
        reader.set_callbacks(gst_app::AppSinkCallbacks::builder().new_sample(move |sink| {
            let sample = sink.pull_sample().map_err(|_| gst::FlowError::Eos)?;
            if let Some(code) = read(&sample) {
                let _ = found.try_send(Ok(code));
            }
            Ok(gst::FlowSuccess::Ok)
        }).build());
        let watch = pipeline.bus().ok_or("no bus")?.add_watch_local(move |_, message| {
            if let gst::MessageView::Error(e) = message.view() {
                let _ = broken.try_send(Err(e.error().to_string()));
            }
            glib::ControlFlow::Continue
        }).map_err(|e| e.to_string())?;
        let camera = Self { pipeline, _watch: watch, _remote: remote };
        camera.pipeline.set_state(gst::State::Playing).map_err(|e| e.to_string())?;
        Ok(camera)
    }
}

fn read(sample: &gst::Sample) -> Option<String> {
    let shape = sample.caps()?.structure(0)?;
    let (width, height) = (shape.get::<i32>("width").ok()? as usize, shape.get::<i32>("height").ok()? as usize);
    let map = sample.buffer()?.map_readable().ok()?;
    // Each line may be followed by a few bytes of filling.
    let line = map.len() / height.max(1);
    let bright: Vec<u8> = map.chunks(line.max(1)).take(height).flat_map(|l| l.iter().take(width)).copied().collect();
    (bright.len() == width * height).then(|| family_album_node::code::read(&bright, width as u32, height as u32)).flatten()
}

fn unusable(why: &str) -> String {
    eprintln!("camera: {why}");
    tr("Die Kamera geht gerade nicht. Öffne stattdessen ein Bild des Codes.", "The camera does not work right now. Open a picture of the code instead.")
}

/// Shows what the camera sees until it sees an invitation.
pub async fn scan(shown: &Rc<Shown>) -> Option<String> {
    let remote = match stand_in() {
        Some(_) => None,
        None => match allowed().await {
            Ok(Some(fd)) => Some(fd),
            Ok(None) => return None,
            Err(e) => return shown.tell(Err(unusable(&e.to_string()))),
        },
    };
    let screen = gtk::Picture::builder().content_fit(gtk::ContentFit::Cover).hexpand(true).vexpand(true).overflow(gtk::Overflow::Hidden).build();
    screen.add_css_class("card");
    let what = gtk::Label::builder().label(tr("Halte den Code auf dem Handy vor die Kamera. Siehst du nur einen hellen Fleck, stell ihn mit dem Regler darunter dunkler.", "Hold the code on the phone in front of the camera. If you only see a bright spot, dim it with the slider below it.")).wrap(true).justify(gtk::Justification::Center).build();
    let whole = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(18).margin_start(24).margin_end(24).margin_top(6).margin_bottom(24).build();
    whole.append(&screen);
    whole.append(&what);
    let bars = adw::ToolbarView::builder().content(&whole).build();
    bars.add_top_bar(&adw::HeaderBar::new());
    let dialog = adw::Dialog::builder().title(tr("Code scannen", "Scan Code")).content_width(480).content_height(460).child(&bars).build();
    let (found, finds) = async_channel::bounded(1);
    let camera = RefCell::new(Some(shown.tell(Camera::start(remote, &screen, found.clone()).map_err(|e| unusable(&e.to_string())))?));
    dialog.connect_closed(move |_| {
        // Off at once, whether something was found or not.
        camera.take();
        found.close();
    });
    dialog.present(Some(&shown.window));
    let result = finds.recv().await.ok();
    dialog.close();
    match result? {
        Ok(code) => Some(code),
        Err(e) => shown.tell(Err(unusable(&e))),
    }
}

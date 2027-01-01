//! Videos: played straight from the encrypted pieces, so that nothing readable reaches the disk.

use crate::core::Result;
use family_album_node::Album;
use gst::prelude::*;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gdk, glib};
use std::cell::{Cell, RefCell};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

fn text(e: impl std::fmt::Display) -> String {
    e.to_string()
}

mod film {
    use super::*;

    /// What GTK needs to play and steer something.
    #[derive(Default)]
    pub struct Film {
        pub player: RefCell<Option<gst::Element>>,
        pub watch: RefCell<Option<gst::bus::BusWatchGuard>>,
        pub picture: RefCell<Option<gdk::Paintable>>,
        pub seeking: Cell<bool>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Film {
        const NAME: &'static str = "LeporelloFilm";
        type Type = super::Film;
        type ParentType = gtk::MediaStream;
        type Interfaces = (gdk::Paintable,);
    }

    impl ObjectImpl for Film {
        fn dispose(&self) {
            self.obj().close();
        }
    }

    impl PaintableImpl for Film {
        fn current_image(&self) -> gdk::Paintable {
            self.picture.borrow().as_ref().map_or_else(|| gdk::Paintable::new_empty(0, 0), |p| p.current_image())
        }

        fn intrinsic_width(&self) -> i32 {
            self.picture.borrow().as_ref().map_or(0, |p| p.intrinsic_width())
        }

        fn intrinsic_height(&self) -> i32 {
            self.picture.borrow().as_ref().map_or(0, |p| p.intrinsic_height())
        }

        fn intrinsic_aspect_ratio(&self) -> f64 {
            self.picture.borrow().as_ref().map_or(0., |p| p.intrinsic_aspect_ratio())
        }

        fn snapshot(&self, snapshot: &gdk::Snapshot, width: f64, height: f64) {
            if let Some(picture) = &*self.picture.borrow() {
                picture.snapshot(snapshot, width, height);
            }
        }
    }

    impl MediaStreamImpl for Film {
        fn play(&self) -> bool {
            let player = self.player.borrow().clone();
            player.is_some_and(|p| {
                if self.obj().is_ended() {
                    let _ = p.seek_simple(gst::SeekFlags::FLUSH | gst::SeekFlags::ACCURATE, gst::ClockTime::ZERO);
                }
                p.set_state(gst::State::Playing).is_ok()
            })
        }

        fn pause(&self) {
            if let Some(player) = self.player.borrow().clone() {
                let _ = player.set_state(gst::State::Paused);
            }
        }

        fn seek(&self, to: i64) {
            let Some(player) = self.player.borrow().clone() else { return };
            match player.seek_simple(gst::SeekFlags::FLUSH | gst::SeekFlags::ACCURATE, gst::ClockTime::from_useconds(to.max(0) as u64)) {
                Ok(()) => self.seeking.set(true),
                Err(_) => self.obj().seek_failed(),
            }
        }

        fn update_audio(&self, muted: bool, volume: f64) {
            if let Some(player) = self.player.borrow().clone() {
                player.set_property("mute", muted);
                // As GTK does it: the ear does not hear evenly.
                player.set_property("volume", volume * volume * volume);
            }
        }

        fn realize(&self, _: gdk::Surface) {}

        fn unrealize(&self, _: gdk::Surface) {}
    }
}

glib::wrapper! {
    pub struct Film(ObjectSubclass<film::Film>) @extends gtk::MediaStream, @implements gdk::Paintable;
}

impl Film {
    /// The original has to be here completely.
    pub fn open(album: Arc<Album>, picture: i64, len: u64) -> Result<Self> {
        gst::init().map_err(text)?;
        let film: Self = glib::Object::new();
        let sink = gst::ElementFactory::make("gtk4paintablesink").build().map_err(text)?;
        let shown = sink.property::<gdk::Paintable>("paintable");
        shown.connect_invalidate_contents(glib::clone!(#[weak] film, move |_| film.invalidate_contents()));
        shown.connect_invalidate_size(glib::clone!(#[weak] film, move |_| film.invalidate_size()));
        let player = gst::ElementFactory::make("playbin3").property("uri", "appsrc://").property("video-sink", &sink).build().map_err(text)?;
        player.connect("source-setup", false, move |values| {
            let source = values[1].get::<gst::Element>().ok()?.downcast::<gst_app::AppSrc>().ok()?;
            feed(&source, album.clone(), picture, len);
            None
        });
        let bus = player.bus().ok_or("no bus")?;
        let watch = bus.add_watch_local(glib::clone!(#[weak] film, #[upgrade_or] glib::ControlFlow::Break, move |_, message| {
            film.hear(message);
            glib::ControlFlow::Continue
        })).map_err(text)?;
        film.imp().picture.replace(Some(shown));
        film.imp().player.replace(Some(player.clone()));
        film.imp().watch.replace(Some(watch));
        player.set_state(gst::State::Paused).map_err(text)?;
        glib::timeout_add_local(Duration::from_millis(200), glib::clone!(#[weak] film, #[upgrade_or] glib::ControlFlow::Break, move || {
            let Some(player) = film.imp().player.borrow().clone() else { return glib::ControlFlow::Break };
            if film.is_prepared() && film.is_playing() && !film.imp().seeking.get() {
                if let Some(at) = player.query_position::<gst::ClockTime>() {
                    film.update(at.useconds() as i64);
                }
            }
            glib::ControlFlow::Continue
        }));
        Ok(film)
    }

    fn hear(&self, message: &gst::Message) {
        let Some(player) = self.imp().player.borrow().clone() else { return };
        match message.view() {
            gst::MessageView::AsyncDone(_) => {
                if !self.is_prepared() {
                    let length = player.query_duration::<gst::ClockTime>();
                    self.stream_prepared(true, true, length.is_some(), length.map_or(0, |l| l.useconds() as i64));
                }
                if self.imp().seeking.take() {
                    self.seek_success();
                    if let Some(at) = player.query_position::<gst::ClockTime>() {
                        self.update(at.useconds() as i64);
                    }
                }
            }
            gst::MessageView::Eos(_) => self.stream_ended(),
            gst::MessageView::Error(e) => {
                let error = e.error();
                self.close();
                self.set_error(error);
            }
            _ => {}
        }
    }

    /// Ends it and gives back what it holds.
    pub fn close(&self) {
        self.imp().watch.take();
        let player = self.imp().player.take();
        if let Some(player) = player {
            let _ = player.set_state(gst::State::Null);
        }
    }
}

/// Hands over the parts that the player asks for, in whatever order.
fn feed(source: &gst_app::AppSrc, album: Arc<Album>, picture: i64, len: u64) {
    source.set_stream_type(gst_app::AppStreamType::RandomAccess);
    source.set_format(gst::Format::Bytes);
    source.set_size(len as i64);
    let at = Arc::new(AtomicU64::new(0));
    let next = at.clone();
    source.set_callbacks(gst_app::AppSrcCallbacks::builder()
        .need_data(move |source, wanted| {
            let from = at.load(Ordering::SeqCst);
            let wanted = if wanted == u32::MAX { 65_536 } else { wanted as u64 }.min(len.saturating_sub(from)) as usize;
            let mut all = Vec::with_capacity(wanted);
            while all.len() < wanted {
                match album.read(picture, from + all.len() as u64, (wanted - all.len()).min(4_000_000) as u32) {
                    Ok(some) if !some.is_empty() => all.extend(some),
                    _ => break,
                }
            }
            if all.is_empty() {
                let _ = source.end_of_stream();
                return;
            }
            at.store(from + all.len() as u64, Ordering::SeqCst);
            let mut buffer = gst::Buffer::from_mut_slice(all);
            buffer.get_mut().expect("just made").set_offset(from);
            let _ = source.push_buffer(buffer);
        })
        .seek_data(move |_, to| {
            next.store(to, Ordering::SeqCst);
            true
        })
        .build());
}

pub struct About {
    pub frame: image::DynamicImage,
    pub seconds: u32,
    /// As a clock here showed it.
    pub taken: Option<i64>,
}

/// The first frame the right way up, the length and the time. None if it cannot be read here.
pub fn look(file: &Path) -> Option<About> {
    gst::init().ok()?;
    let sink = gst::parse::bin_from_description(
        "videoflip video-direction=auto ! videoconvertscale ! video/x-raw,format=RGB,pixel-aspect-ratio=1/1 ! appsink name=out max-buffers=1 sync=false", true,
    ).ok()?;
    let out = sink.by_name("out")?.downcast::<gst_app::AppSink>().ok()?;
    let player = gst::ElementFactory::make("playbin3").property("uri", glib::filename_to_uri(file, None).ok()?).property("video-sink", &sink).build().ok()?;
    player.set_property_from_str("flags", "video");
    let about = || {
        player.set_state(gst::State::Paused).ok()?;
        let (bus, mut taken) = (player.bus()?, None);
        loop {
            let message = bus.timed_pop_filtered(gst::ClockTime::from_seconds(20), &[gst::MessageType::AsyncDone, gst::MessageType::Error, gst::MessageType::Tag])?;
            match message.view() {
                gst::MessageView::Tag(t) => taken = taken.or_else(|| time(&t.tags())),
                gst::MessageView::AsyncDone(_) => break,
                _ => return None,
            }
        }
        let sample = out.try_pull_preroll(gst::ClockTime::from_seconds(5))?;
        let caps = sample.caps()?.structure(0)?;
        let (width, height) = (caps.get::<i32>("width").ok()? as usize, caps.get::<i32>("height").ok()? as usize);
        let data = sample.buffer()?.map_readable().ok()?;
        // Rows are filled up to whole words.
        let row = (width * 3).next_multiple_of(4);
        let rows: Vec<u8> = data.chunks(row).take(height).flat_map(|r| r.iter().take(width * 3).copied()).collect();
        let frame = image::RgbImage::from_raw(width as u32, height as u32, rows)?.into();
        let length = player.query_duration::<gst::ClockTime>().map_or(0, |l| l.mseconds());
        Some(About { frame, seconds: ((length + 500) / 1000).max(1) as u32, taken })
    };
    let about = about();
    let _ = player.set_state(gst::State::Null);
    about
}

/// Many devices write 1904 if they do not know the time.
fn time(tags: &gst::TagListRef) -> Option<i64> {
    let at = tags.get::<gst::tags::DateTime>()?.get().to_g_date_time().ok()?.to_local().ok()?;
    (at.year() > 1970).then(|| at.to_unix() + at.utc_offset().as_seconds())
}

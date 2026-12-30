use std::{
    ffi::c_void,
    sync::{Arc, Mutex},
    time::Duration,
};

use gpui_kit::{Window, hsla};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use souvlaki::{MediaControlEvent, MediaControls, MediaMetadata, MediaPlayback, MediaPosition, PlatformConfig};

/// Bridges Resona playback with Windows System Media Transport Controls (SMTC) & hardware media keys.
pub struct SmtcController {
    controls: Arc<Mutex<Option<MediaControls>>>,
}

impl SmtcController {
    pub fn new(window: &Window, on_event: impl Fn(MediaControlEvent) + Send + 'static) -> Self {
        let controls = Self::attach_window(window, on_event);
        Self {
            controls: Arc::new(Mutex::new(controls)),
        }
    }

    fn attach_window(
        window: &Window,
        on_event: impl Fn(MediaControlEvent) + Send + 'static,
    ) -> Option<MediaControls> {
        let handle = HasWindowHandle::window_handle(window).ok()?;
        let hwnd: *mut c_void = match handle.as_raw() {
            RawWindowHandle::Win32(h) => h.hwnd.get() as *mut c_void,
            _ => return None,
        };
        let config = PlatformConfig {
            display_name: "Resona",
            dbus_name: "resona",
            hwnd: Some(hwnd),
        };
        let mut mc = MediaControls::new(config).ok()?;
        mc.attach(on_event).ok()?;
        Some(mc)
    }

    pub fn set_metadata(
        &self,
        title: &str,
        artist: &str,
        album: Option<&str>,
        cover_url: Option<&str>,
        duration_secs: f32,
    ) {
        if let Some(mc) = self.controls.lock().unwrap().as_mut() {
            let duration = (duration_secs > 0.0).then(|| Duration::from_secs_f32(duration_secs));
            let _ = mc.set_metadata(MediaMetadata {
                title: Some(title),
                artist: Some(artist),
                album,
                cover_url,
                duration,
            });
        }
    }

    pub fn set_playback(&self, playing: bool, pos_secs: f32) {
        if let Some(mc) = self.controls.lock().unwrap().as_mut() {
            let progress = Some(MediaPosition(Duration::from_secs_f32(pos_secs.max(0.0))));
            let state = if playing {
                MediaPlayback::Playing { progress }
            } else {
                MediaPlayback::Paused { progress }
            };
            let _ = mc.set_playback(state);
        }
    }
}

pub fn default_ambient_tint() -> gpui_kit::Hsla {
    hsla(217. / 360., 0.72, 0.54, 1.0)
}

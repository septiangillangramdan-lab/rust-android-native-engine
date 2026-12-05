use ndk::native_window::NativeWindow;
use std::sync::{Mutex, OnceLock};

pub struct SurfaceState {
    pub window: NativeWindow,
    pub width: u32,
    pub height: u32,
}

static SURFACE: OnceLock<Mutex<Option<SurfaceState>>> = OnceLock::new();

fn storage() -> &'static Mutex<Option<SurfaceState>> {
    SURFACE.get_or_init(|| Mutex::new(None))
}

pub fn set_surface(window: NativeWindow) {
    let mut state = storage()
        .lock()
        .unwrap_or_else(|e| e.into_inner());

    *state = Some(SurfaceState {
        window,
        width: 0,
        height: 0,
    });

    println!("[SURFACE] NativeWindow stored");
}

pub fn resize_surface(width: u32, height: u32) {
    let mut state = storage()
        .lock()
        .unwrap_or_else(|e| e.into_inner());

    if let Some(surface) = state.as_mut() {
        surface.width = width;
        surface.height = height;

        println!(
            "[SURFACE] Updated: {} x {}",
            surface.width,
            surface.height
        );
    } else {
        println!("[SURFACE] Resize ignored: no active window");
    }
}

pub fn clear_surface() {
    let mut state = storage()
        .lock()
        .unwrap_or_else(|e| e.into_inner());

    *state = None;

    println!("[SURFACE] NativeWindow released");
}

pub fn is_surface_ready() -> bool {
    let state = storage()
        .lock()
        .unwrap_or_else(|e| e.into_inner());

    state.as_ref().is_some_and(|surface| {
        surface.width > 0 && surface.height > 0
    })
}

//! Local Android platform probe. No protocol or network implementation.

#[cfg(any(target_os = "android", test))]
const LINES: [&str; 3] = ["IDEAL MESH", "SONDA ANDROID", "REDE DESLIGADA"];

#[cfg(any(target_os = "android", test))]
fn glyph(c: u8) -> [u8; 7] {
    match c {
        b'A' => [14, 17, 17, 31, 17, 17, 17],
        b'B' => [30, 17, 17, 30, 17, 17, 30],
        b'C' => [14, 17, 16, 16, 16, 17, 14],
        b'D' => [30, 17, 17, 17, 17, 17, 30],
        b'E' => [31, 16, 16, 30, 16, 16, 31],
        b'F' => [31, 16, 16, 30, 16, 16, 16],
        b'G' => [14, 17, 16, 23, 17, 17, 15],
        b'H' => [17, 17, 17, 31, 17, 17, 17],
        b'I' => [14, 4, 4, 4, 4, 4, 14],
        b'J' => [7, 2, 2, 2, 18, 18, 12],
        b'K' => [17, 18, 20, 24, 20, 18, 17],
        b'L' => [16, 16, 16, 16, 16, 16, 31],
        b'M' => [17, 27, 21, 21, 17, 17, 17],
        b'N' => [17, 25, 21, 19, 17, 17, 17],
        b'O' => [14, 17, 17, 17, 17, 17, 14],
        b'P' => [30, 17, 17, 30, 16, 16, 16],
        b'Q' => [14, 17, 17, 17, 21, 18, 13],
        b'R' => [30, 17, 17, 30, 20, 18, 17],
        b'S' => [15, 16, 16, 14, 1, 1, 30],
        b'T' => [31, 4, 4, 4, 4, 4, 4],
        b'U' => [17, 17, 17, 17, 17, 17, 14],
        b'V' => [17, 17, 17, 17, 17, 10, 4],
        b'W' => [17, 17, 17, 21, 21, 21, 10],
        b'X' => [17, 17, 10, 4, 10, 17, 17],
        b'Y' => [17, 17, 10, 4, 4, 4, 4],
        b'Z' => [31, 1, 2, 4, 8, 16, 31],
        _ => [0; 7],
    }
}

#[cfg(any(target_os = "android", test))]
fn draw(pixels: &mut [u32], width: usize, height: usize, stride: usize) -> bool {
    let Some(length) = stride.checked_mul(height) else {
        return false;
    };
    if width > stride || length > pixels.len() || width == 0 || height == 0 {
        return false;
    }
    let background = u32::from_ne_bytes([15, 24, 38, 255]);
    let foreground = u32::from_ne_bytes([102, 224, 194, 255]);
    pixels[..length].fill(background);
    let longest = LINES.iter().map(|line| line.len()).max().unwrap_or(1);
    let scale = (width / (longest * 6 + 4)).min(height / (LINES.len() * 9 + 4));
    if scale == 0 {
        return true;
    }
    let top = (height - (LINES.len() * 9 - 2) * scale) / 2;
    for (line_index, line) in LINES.iter().enumerate() {
        let left = (width - (line.len() * 6 - 1) * scale) / 2;
        for (column, character) in line.bytes().enumerate() {
            for (row, bits) in glyph(character).iter().enumerate() {
                for bit in 0..5 {
                    if bits & (1 << (4 - bit)) == 0 {
                        continue;
                    }
                    for dy in 0..scale {
                        let y = top + (line_index * 9 + row) * scale + dy;
                        let x = left + (column * 6 + bit) * scale;
                        pixels[y * stride + x..y * stride + x + scale].fill(foreground);
                    }
                }
            }
        }
    }
    true
}

#[cfg(target_os = "android")]
mod android {
    use super::draw;
    use std::{
        ffi::{CStr, OsStr, c_char, c_void},
        os::unix::ffi::OsStrExt,
        path::PathBuf,
        ptr,
        sync::OnceLock,
    };

    static DATA_DIR: OnceLock<PathBuf> = OnceLock::new();

    fn record_state(state: &[u8]) {
        if let Some(dir) = DATA_DIR.get() {
            let _ = std::fs::write(dir.join("ideal_mesh_probe_state"), state);
        }
    }

    type ActivityCallback = Option<unsafe extern "C" fn(*mut c_void)>;
    type WindowCallback = Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>;

    // Field order follows ANativeActivityCallbacks in native_activity.h.
    #[repr(C)]
    struct Callbacks {
        start: ActivityCallback,
        resume: ActivityCallback,
        save: Option<unsafe extern "C" fn(*mut c_void, *mut usize) -> *mut c_void>,
        pause: ActivityCallback,
        stop: ActivityCallback,
        destroy: ActivityCallback,
        focus: Option<unsafe extern "C" fn(*mut c_void, i32)>,
        window_created: WindowCallback,
        window_resized: WindowCallback,
        window_redraw: WindowCallback,
        window_destroyed: WindowCallback,
        input_created: WindowCallback,
        input_destroyed: WindowCallback,
        content_rect: WindowCallback,
        configuration: ActivityCallback,
        low_memory: ActivityCallback,
    }

    // Prefix through internalDataPath, matching ANativeActivity in native_activity.h.
    #[repr(C)]
    struct ActivityPrefix {
        callbacks: *mut Callbacks,
        vm: *mut c_void,
        env: *mut c_void,
        clazz: *mut c_void,
        internal_data_path: *const c_char,
    }

    #[repr(C)]
    struct WindowBuffer {
        width: i32,
        height: i32,
        stride: i32,
        format: i32,
        bits: *mut c_void,
        reserved: [u32; 6],
    }

    // Guard the NDK layout assumptions used by the native callbacks.
    const _: () = {
        use std::mem::{offset_of, size_of};
        let pointer = size_of::<*mut c_void>();
        assert!(size_of::<Callbacks>() == 16 * pointer);
        assert!(offset_of!(Callbacks, window_created) == 7 * pointer);
        assert!(offset_of!(Callbacks, window_resized) == 8 * pointer);
        assert!(offset_of!(Callbacks, window_redraw) == 9 * pointer);
        assert!(offset_of!(ActivityPrefix, internal_data_path) == 4 * pointer);
        assert!(offset_of!(WindowBuffer, bits) == 16);
        assert!(offset_of!(WindowBuffer, reserved) == 16 + pointer);
        assert!(size_of::<WindowBuffer>() == 40 + pointer);
    };

    #[link(name = "android")]
    unsafe extern "C" {
        fn ANativeWindow_setBuffersGeometry(
            window: *mut c_void,
            w: i32,
            h: i32,
            format: i32,
        ) -> i32;
        fn ANativeWindow_lock(
            window: *mut c_void,
            buffer: *mut WindowBuffer,
            dirty: *mut c_void,
        ) -> i32;
        fn ANativeWindow_unlockAndPost(window: *mut c_void) -> i32;
    }

    #[link(name = "log")]
    unsafe extern "C" {
        fn __android_log_write(priority: i32, tag: *const c_char, text: *const c_char) -> i32;
    }

    fn log_event(message: &'static [u8]) {
        // Both strings are static and NUL-terminated.
        unsafe { __android_log_write(4, c"IdealMeshProbe".as_ptr(), message.as_ptr().cast()) };
    }

    unsafe extern "C" fn redraw(_: *mut c_void, window: *mut c_void) {
        if window.is_null() {
            return;
        }
        let mut buffer = std::mem::MaybeUninit::<WindowBuffer>::zeroed();
        // The framework owns the window during this callback.
        if unsafe { ANativeWindow_lock(window, buffer.as_mut_ptr(), ptr::null_mut()) } != 0 {
            return;
        }
        // A successful lock initializes the buffer. Always unlock before returning.
        let buffer = unsafe { buffer.assume_init() };
        let mut rendered = false;
        if buffer.format == 1
            && buffer.width > 0
            && buffer.height > 0
            && buffer.stride >= buffer.width
            && !buffer.bits.is_null()
            && buffer.bits.is_aligned()
        {
            let stride = buffer.stride as usize;
            let height = buffer.height as usize;
            if let Some(length) = stride
                .checked_mul(height)
                .filter(|&n| n <= 64 * 1024 * 1024)
            {
                // The locked RGBA buffer owns at least stride * height pixels.
                let pixels =
                    unsafe { std::slice::from_raw_parts_mut(buffer.bits.cast::<u32>(), length) };
                rendered = draw(pixels, buffer.width as usize, height, stride);
            }
        }
        let posted = unsafe { ANativeWindow_unlockAndPost(window) };
        if posted == 0 && rendered {
            log_event(b"frame_rendered\0");
            record_state(b"frame_rendered");
        }
    }

    unsafe extern "C" fn created(activity: *mut c_void, window: *mut c_void) {
        if !window.is_null() {
            // Request RGBA_8888, retaining the window's dimensions.
            unsafe { ANativeWindow_setBuffersGeometry(window, 0, 0, 1) };
            unsafe { redraw(activity, window) };
        }
    }

    #[unsafe(no_mangle)]
    unsafe extern "C" fn ANativeActivity_onCreate(
        activity: *mut ActivityPrefix,
        _: *mut c_void,
        _: usize,
    ) {
        // Android provides the activity and its callback table for this call.
        if let Some(activity) = unsafe { activity.as_mut() }
            && let Some(callbacks) = unsafe { activity.callbacks.as_mut() }
        {
            if !activity.internal_data_path.is_null() {
                // The framework owns this NUL-terminated path for the activity lifetime.
                let path = unsafe { CStr::from_ptr(activity.internal_data_path) };
                let _ = DATA_DIR.set(PathBuf::from(OsStr::from_bytes(path.to_bytes())));
                record_state(b"activity_created");
            }
            callbacks.window_created = Some(created);
            callbacks.window_resized = Some(redraw);
            callbacks.window_redraw = Some(redraw);
            log_event(b"activity_created\0");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_without_touching_outside_the_buffer() {
        let mut pixels = vec![0; 410 * 200 + 1];
        assert!(draw(&mut pixels, 400, 200, 410));
        assert_eq!(pixels[410 * 200], 0);
        assert!(pixels.contains(&u32::from_ne_bytes([102, 224, 194, 255])));
    }

    #[test]
    fn rejects_invalid_dimensions() {
        let mut pixels = [0; 8];
        assert!(!draw(&mut pixels, 9, 1, 8));
        assert!(!draw(&mut pixels, 1, usize::MAX, 8));
        assert!(!draw(&mut pixels, 0, 1, 8));
        assert!(draw(&mut pixels, 1, 1, 8));
    }
}

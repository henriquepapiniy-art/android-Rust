//! Esqueleto da interface leve para o Galaxy J1 Ace (Android 5.1.1, API 22).
//!
//! O APK usa `android.app.NativeActivity`, que carrega esta biblioteca e chama
//! `ANativeActivity_onCreate`. Sem terminal e sem ADB no aparelho, os eventos
//! do ciclo de vida vão para um arquivo de log no cartão de memória.
//! Ainda não há desenho na tela: a janela fica preta por enquanto.

use std::ffi::{c_char, c_void};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

const LOG_NAME: &str = "j1ace-shell.log";
const SD_DIR: &str = "/sdcard";

fn log_path() -> PathBuf {
    let sd = PathBuf::from(SD_DIR);
    if sd.is_dir() {
        sd.join(LOG_NAME)
    } else {
        std::env::temp_dir().join(LOG_NAME)
    }
}

fn log(msg: &str) {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(log_path()) {
        let _ = writeln!(f, "[{stamp}] {msg}");
    }
}

/// Espelha `ANativeActivity` do NDK (native_activity.h). Mantenha a ordem dos campos.
#[repr(C)]
pub struct ANativeActivity {
    callbacks: *mut ANativeActivityCallbacks,
    vm: *mut c_void,
    env: *mut c_void,
    clazz: *mut c_void,
    internal_data_path: *const c_char,
    external_data_path: *const c_char,
    sdk_version: i32,
    instance: *mut c_void,
    asset_manager: *mut c_void,
    obb_path: *const c_char,
}

/// Espelha `ANativeActivityCallbacks` do NDK, na mesma ordem.
#[repr(C)]
pub struct ANativeActivityCallbacks {
    on_start: Option<extern "C" fn(*mut ANativeActivity)>,
    on_resume: Option<extern "C" fn(*mut ANativeActivity)>,
    on_save_instance_state:
        Option<extern "C" fn(*mut ANativeActivity, *mut usize) -> *mut c_void>,
    on_pause: Option<extern "C" fn(*mut ANativeActivity)>,
    on_stop: Option<extern "C" fn(*mut ANativeActivity)>,
    on_destroy: Option<extern "C" fn(*mut ANativeActivity)>,
    on_window_focus_changed: Option<extern "C" fn(*mut ANativeActivity, i32)>,
    on_native_window_created: Option<extern "C" fn(*mut ANativeActivity, *mut c_void)>,
    on_native_window_resized: Option<extern "C" fn(*mut ANativeActivity, *mut c_void)>,
    on_native_window_redraw_needed: Option<extern "C" fn(*mut ANativeActivity, *mut c_void)>,
    on_native_window_destroyed: Option<extern "C" fn(*mut ANativeActivity, *mut c_void)>,
    on_input_queue_created: Option<extern "C" fn(*mut ANativeActivity, *mut c_void)>,
    on_input_queue_destroyed: Option<extern "C" fn(*mut ANativeActivity, *mut c_void)>,
    on_configuration_changed: Option<extern "C" fn(*mut ANativeActivity)>,
    on_low_memory: Option<extern "C" fn(*mut ANativeActivity)>,
}

extern "C" fn on_start(_a: *mut ANativeActivity) {
    log("onStart");
}
extern "C" fn on_resume(_a: *mut ANativeActivity) {
    log("onResume");
}
extern "C" fn on_save_instance_state(_a: *mut ANativeActivity, out_len: *mut usize) -> *mut c_void {
    // Sem estado salvo: o framework recebe NULL.
    unsafe {
        if !out_len.is_null() {
            *out_len = 0;
        }
    }
    std::ptr::null_mut()
}
extern "C" fn on_pause(_a: *mut ANativeActivity) {
    log("onPause");
}
extern "C" fn on_stop(_a: *mut ANativeActivity) {
    log("onStop");
}
extern "C" fn on_destroy(_a: *mut ANativeActivity) {
    log("onDestroy");
}
extern "C" fn on_window_focus_changed(_a: *mut ANativeActivity, focused: i32) {
    log(&format!("onWindowFocusChanged focused={focused}"));
}
extern "C" fn on_native_window_created(_a: *mut ANativeActivity, _w: *mut c_void) {
    log("onNativeWindowCreated");
}
extern "C" fn on_native_window_resized(_a: *mut ANativeActivity, _w: *mut c_void) {
    log("onNativeWindowResized");
}
extern "C" fn on_native_window_redraw_needed(_a: *mut ANativeActivity, _w: *mut c_void) {
    log("onNativeWindowRedrawNeeded");
}
extern "C" fn on_native_window_destroyed(_a: *mut ANativeActivity, _w: *mut c_void) {
    log("onNativeWindowDestroyed");
}
extern "C" fn on_input_queue_created(_a: *mut ANativeActivity, _q: *mut c_void) {
    log("onInputQueueCreated");
}
extern "C" fn on_input_queue_destroyed(_a: *mut ANativeActivity, _q: *mut c_void) {
    log("onInputQueueDestroyed");
}
extern "C" fn on_configuration_changed(_a: *mut ANativeActivity) {
    log("onConfigurationChanged");
}
extern "C" fn on_low_memory(_a: *mut ANativeActivity) {
    log("onLowMemory");
}

static mut CALLBACKS: ANativeActivityCallbacks = ANativeActivityCallbacks {
    on_start: Some(on_start),
    on_resume: Some(on_resume),
    on_save_instance_state: Some(on_save_instance_state),
    on_pause: Some(on_pause),
    on_stop: Some(on_stop),
    on_destroy: Some(on_destroy),
    on_window_focus_changed: Some(on_window_focus_changed),
    on_native_window_created: Some(on_native_window_created),
    on_native_window_resized: Some(on_native_window_resized),
    on_native_window_redraw_needed: Some(on_native_window_redraw_needed),
    on_native_window_destroyed: Some(on_native_window_destroyed),
    on_input_queue_created: Some(on_input_queue_created),
    on_input_queue_destroyed: Some(on_input_queue_destroyed),
    on_configuration_changed: Some(on_configuration_changed),
    on_low_memory: Some(on_low_memory),
};

/// Ponto de entrada chamado pelo `NativeActivity` do Android.
///
/// # Safety
/// Chamado pelo framework do Android com um ponteiro válido para `ANativeActivity`.
#[no_mangle]
pub unsafe extern "C" fn ANativeActivity_onCreate(
    activity: *mut ANativeActivity,
    _saved_state: *mut c_void,
    _saved_state_size: usize,
) {
    log("ANativeActivity_onCreate: iniciado");
    if !activity.is_null() {
        (*activity).callbacks = std::ptr::addr_of_mut!(CALLBACKS);
    }
}

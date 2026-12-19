use std::{
    cell::{Cell, LazyCell},
    ffi::c_void,
    path::PathBuf,
};

use ufb::{OpenOptions, Platform, SaveOptions};

thread_local! {
    static PLATFORM: LazyCell<Box<dyn Platform>> = LazyCell::new(|| Box::new(ufb::create_platform()));
    static LAST_ERROR: Cell<Option<ufb::Error>> = Cell::new(None);
}

// ---- COMMON ----

#[repr(i8)]
pub enum RESULT {
    CANCEL = 0,
    OK = 1,
    ERR = -1,
}

#[repr(C)]
pub struct RawString {
    pub str_ptr: *const u8,
    pub str_len: u32,
    pub handle: *mut c_void,
}

fn create_raw_string(value: String) -> RawString {
    RawString {
        str_ptr: value.as_ptr(),
        str_len: value.len() as _,
        handle: Box::into_raw(Box::new(value)) as *mut c_void,
    }
}

pub extern "C" fn ufb_take_last_error(out: *mut RawString) -> bool {
    let Some(data) = LAST_ERROR.take() else {
        return false;
    };

    let message = data.to_string();
    unsafe {
        *out = create_raw_string(message);
    }
    true
}

pub extern "C" fn ufb_raw_string_free(handle: *mut c_void) {
    unsafe {
        drop(Box::from_raw(handle as *mut String));
    }
}

unsafe fn handle_path_result(result: ufb::Result<Option<PathBuf>>, out: *mut RawString) -> RESULT {
    match result {
        Ok(None) => RESULT::CANCEL,
        Ok(Some(value)) => {
            unsafe { *out = create_raw_string(value.to_string_lossy().into_owned()) }
            RESULT::OK
        }
        Err(err) => {
            LAST_ERROR.with(|e| e.set(Some(err)));
            RESULT::ERR
        }
    }
}

// ----- SAVE -----

pub extern "C" fn ufb_platform_save(options: *const SaveOptions, out: *mut RawString) -> RESULT {
    let options = unsafe { &*options };
    PLATFORM.with(|p| unsafe { handle_path_result(p.save(options), out) })
}

pub extern "C" fn ufb_save_options_create() -> *mut SaveOptions {
    Box::into_raw(Box::new(SaveOptions::default()))
}

pub extern "C" fn ufb_save_options_free(ptr: *mut SaveOptions) {
    unsafe {
        drop(Box::from_raw(ptr));
    }
}

// ----- OPEN -----

pub extern "C" fn ufb_platform_open(options: *const OpenOptions, out: *mut RawString) -> RESULT {
    let options = unsafe { &*options };
    PLATFORM.with(|p| unsafe { handle_path_result(p.open(options), out) })
}

pub extern "C" fn ufb_open_options_create() -> *mut OpenOptions {
    Box::into_raw(Box::new(OpenOptions::default()))
}

pub extern "C" fn ufb_open_options_free(ptr: *mut OpenOptions) {
    unsafe {
        drop(Box::from_raw(ptr));
    }
}

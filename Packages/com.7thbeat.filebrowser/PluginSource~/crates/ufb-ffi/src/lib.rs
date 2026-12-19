use std::{
    cell::{Cell, LazyCell},
    ffi::c_void,
    path::PathBuf,
    str::FromStr,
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

#[repr(C)]
pub struct RawStringArray {
    pub arr_ptr: *const RawString,
    pub arr_len: u32,
    pub handle: *mut c_void,
}

fn create_raw_string_array(value: impl IntoIterator<Item = String>) -> RawStringArray {
    let value = value.into_iter().map(create_raw_string).collect::<Vec<_>>();

    RawStringArray {
        arr_ptr: value.as_ptr(),
        arr_len: value.len() as _,
        handle: Box::into_raw(Box::new(value)) as *mut c_void,
    }
}

fn create_raw_string(value: String) -> RawString {
    RawString {
        str_ptr: value.as_ptr(),
        str_len: value.len() as _,
        handle: Box::into_raw(Box::new(value)) as *mut c_void,
    }
}

#[unsafe(no_mangle)]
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

fn error(error: ufb::Error) -> RESULT {
    LAST_ERROR.with(|v| v.set(Some(error)));
    RESULT::ERR
}

#[unsafe(no_mangle)]
pub extern "C" fn ufb_raw_string_free(handle: *mut c_void) {
    unsafe {
        drop(Box::from_raw(handle as *mut String));
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn ufb_raw_string_array_free(handle: *mut c_void) {
    unsafe {
        drop(Box::from_raw(handle as *mut Vec<RawString>));
    }
}

unsafe fn handle_multi_path_result(
    result: ufb::Result<Option<Vec<PathBuf>>>,
    out: *mut RawStringArray,
) -> RESULT {
    match result {
        Ok(None) => RESULT::CANCEL,
        Ok(Some(value)) => {
            unsafe {
                *out = create_raw_string_array(
                    value.into_iter().map(|x| x.to_string_lossy().into_owned()),
                )
            }
            RESULT::OK
        }
        Err(err) => error(err),
    }
}

unsafe fn handle_path_result(result: ufb::Result<Option<PathBuf>>, out: *mut RawString) -> RESULT {
    match result {
        Ok(None) => RESULT::CANCEL,
        Ok(Some(value)) => {
            unsafe { *out = create_raw_string(value.to_string_lossy().into_owned()) }
            RESULT::OK
        }
        Err(err) => error(err),
    }
}

// ----- SAVE -----

#[unsafe(no_mangle)]
pub extern "C" fn ufb_platform_save(options: *const SaveOptions, out: *mut RawString) -> RESULT {
    let options = unsafe { &*options };
    PLATFORM.with(|p| unsafe { handle_path_result(p.save(options), out) })
}

#[unsafe(no_mangle)]
pub extern "C" fn ufb_save_options_create(out_handle: *mut *mut SaveOptions) -> RESULT {
    unsafe {
        *out_handle = Box::into_raw(Box::new(SaveOptions::default()));
    }

    RESULT::OK
}

#[unsafe(no_mangle)]
pub extern "C" fn ufb_save_options_set_can_create_directories(
    ptr: *mut SaveOptions,
    enable: bool,
) -> RESULT {
    let value = unsafe { &mut *ptr };
    value.can_create_directories = enable;
    RESULT::OK
}

#[unsafe(no_mangle)]
pub extern "C" fn ufb_save_options_set_initial_directory(
    ptr: *mut SaveOptions,
    value_ptr: *const u8,
    value_len: u32,
) -> RESULT {
    let value = unsafe { &mut *ptr };

    if value_ptr.is_null() {
        value.initial_path = None;
        return RESULT::OK;
    }

    let slice = unsafe { std::slice::from_raw_parts(value_ptr, value_len as _) };
    let filename = match str::from_utf8(slice) {
        Ok(value) => value,
        Err(_) => return error(ufb::Error::InvalidValue),
    };
    let path = match PathBuf::from_str(filename) {
        Ok(value) => value,
        Err(_) => return error(ufb::Error::InvalidValue),
    };

    value.initial_path = Some(path);
    RESULT::OK
}

#[unsafe(no_mangle)]
pub extern "C" fn ufb_save_options_set_filename(
    ptr: *mut SaveOptions,
    value_ptr: *const u8,
    value_len: u32,
) -> RESULT {
    let value = unsafe { &mut *ptr };

    if value_ptr.is_null() {
        value.filename = None;
        return RESULT::OK;
    }

    let slice = unsafe { std::slice::from_raw_parts(value_ptr, value_len as _) };
    let filename = match str::from_utf8(slice) {
        Ok(value) => value,
        Err(_) => return error(ufb::Error::InvalidValue),
    };

    value.filename = Some(filename.to_string());
    RESULT::OK
}

#[unsafe(no_mangle)]
pub extern "C" fn ufb_save_options_set_title(
    ptr: *mut SaveOptions,
    value_ptr: *const u8,
    value_len: u32,
) -> RESULT {
    let value = unsafe { &mut *ptr };

    if value_ptr.is_null() {
        value.title = None;
        return RESULT::OK;
    }

    let slice = unsafe { std::slice::from_raw_parts(value_ptr, value_len as _) };
    let title = match str::from_utf8(slice) {
        Ok(value) => value,
        Err(_) => return error(ufb::Error::InvalidValue),
    };

    value.title = Some(title.to_string());
    RESULT::OK
}

#[unsafe(no_mangle)]
pub extern "C" fn ufb_save_options_free(ptr: *mut SaveOptions) {
    unsafe {
        drop(Box::from_raw(ptr));
    }
}

// ----- OPEN -----

#[unsafe(no_mangle)]
pub extern "C" fn ufb_platform_open(options: *const OpenOptions, out: *mut RawString) -> RESULT {
    let options = unsafe { &*options };
    PLATFORM.with(|p| unsafe { handle_path_result(p.open(options), out) })
}

#[unsafe(no_mangle)]
pub extern "C" fn ufb_platform_open_multi(
    options: *const OpenOptions,
    out: *mut RawStringArray,
) -> RESULT {
    let options = unsafe { &*options };
    PLATFORM.with(|p| unsafe { handle_multi_path_result(p.open_multi(options), out) })
}

#[unsafe(no_mangle)]
pub extern "C" fn ufb_open_options_create(out_handle: *mut *mut OpenOptions) -> RESULT {
    unsafe {
        *out_handle = Box::into_raw(Box::new(OpenOptions::default()));
    }

    RESULT::OK
}

#[unsafe(no_mangle)]
pub extern "C" fn ufb_open_options_set_directory_mode(
    ptr: *mut OpenOptions,
    enable: bool,
) -> RESULT {
    let value = unsafe { &mut *ptr };
    value.directory = enable;
    RESULT::OK
}

#[unsafe(no_mangle)]
pub extern "C" fn ufb_open_options_set_can_create_directories(
    ptr: *mut OpenOptions,
    enable: bool,
) -> RESULT {
    let value = unsafe { &mut *ptr };
    value.can_create_directories = enable;
    RESULT::OK
}

#[unsafe(no_mangle)]
pub extern "C" fn ufb_open_options_set_initial_directory(
    ptr: *mut OpenOptions,
    value_ptr: *const u8,
    value_len: u32,
) -> RESULT {
    let value = unsafe { &mut *ptr };

    if value_ptr.is_null() {
        value.initial_path = None;
        return RESULT::OK;
    }

    let slice = unsafe { std::slice::from_raw_parts(value_ptr, value_len as _) };
    let filename = match str::from_utf8(slice) {
        Ok(value) => value,
        Err(_) => return error(ufb::Error::InvalidValue),
    };
    let path = match PathBuf::from_str(filename) {
        Ok(value) => value,
        Err(_) => return error(ufb::Error::InvalidValue),
    };

    value.initial_path = Some(path);
    RESULT::OK
}

#[unsafe(no_mangle)]
pub extern "C" fn ufb_open_options_set_filename(
    ptr: *mut OpenOptions,
    value_ptr: *const u8,
    value_len: u32,
) -> RESULT {
    let value = unsafe { &mut *ptr };

    if value_ptr.is_null() {
        value.filename = None;
        return RESULT::OK;
    }

    let slice = unsafe { std::slice::from_raw_parts(value_ptr, value_len as _) };
    let filename = match str::from_utf8(slice) {
        Ok(value) => value,
        Err(_) => return error(ufb::Error::InvalidValue),
    };

    value.filename = Some(filename.to_string());
    RESULT::OK
}

#[unsafe(no_mangle)]
pub extern "C" fn ufb_open_options_set_title(
    ptr: *mut OpenOptions,
    value_ptr: *const u8,
    value_len: u32,
) -> RESULT {
    let value = unsafe { &mut *ptr };

    if value_ptr.is_null() {
        value.title = None;
        return RESULT::OK;
    }

    let slice = unsafe { std::slice::from_raw_parts(value_ptr, value_len as _) };
    let title = match str::from_utf8(slice) {
        Ok(value) => value,
        Err(_) => return error(ufb::Error::InvalidValue),
    };

    value.title = Some(title.to_string());
    RESULT::OK
}

#[unsafe(no_mangle)]
pub extern "C" fn ufb_open_options_free(ptr: *mut OpenOptions) {
    unsafe {
        drop(Box::from_raw(ptr));
    }
}

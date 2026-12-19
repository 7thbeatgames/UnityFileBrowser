use std::{
    cell::{Cell, LazyCell},
    ffi::c_void,
    path::PathBuf,
    str::FromStr,
};

use ufb::{Filter, OpenOptions, Platform, SaveOptions};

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
#[derive(Debug)]
pub struct RawFilterIn {
    pub name: RawStringIn,
    pub extensions: RawStringIn,
}

#[repr(C)]
#[derive(Debug)]
pub struct RawStringIn {
    pub len: u32,
    pub ptr: *const u8,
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

unsafe fn read_raw_string_input(value: &RawStringIn) -> ufb::Result<Option<String>> {
    if value.ptr.is_null() {
        return Ok(None);
    }

    let slice = unsafe { std::slice::from_raw_parts(value.ptr, value.len as _) };
    let value = match str::from_utf8(slice) {
        Ok(value) => value,
        Err(_) => return Err(ufb::Error::InvalidValue),
    };

    Ok(Some(value.to_string()))
}

unsafe fn read_raw_path_input(value: &RawStringIn) -> ufb::Result<Option<PathBuf>> {
    let result = unsafe { read_raw_string_input(value)? };

    result
        .map(|x| PathBuf::from_str(&x).map_err(|_| ufb::Error::InvalidValue))
        .transpose()
}

unsafe fn read_raw_filter(filter: &RawFilterIn) -> ufb::Result<Filter> {
    unsafe {
        let name = read_raw_string_input(&filter.name)?.ok_or(ufb::Error::InvalidValue)?;
        let extensions =
            read_raw_string_input(&filter.extensions)?.ok_or(ufb::Error::InvalidValue)?;
        let ext = extensions
            .split("\x00")
            .map(|x| x.to_string())
            .collect::<Vec<_>>();

        Ok(Filter { name, ext })
    }
}

unsafe fn read_raw_filters(
    filters_ptr: *const RawFilterIn,
    filters_len: u32,
) -> ufb::Result<Option<Vec<Filter>>> {
    if filters_ptr.is_null() {
        return Ok(None);
    }

    let slice = unsafe { std::slice::from_raw_parts(filters_ptr, filters_len as usize) };

    Ok(Some(
        slice
            .iter()
            .map(|x| unsafe { read_raw_filter(x) })
            .collect::<ufb::Result<_>>()?,
    ))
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

#[unsafe(no_mangle)]
pub extern "C" fn ufb_reveal_path(path: RawStringIn) -> RESULT {
    match unsafe { read_raw_path_input(&path) } {
        Ok(Some(path)) => {
            if ufb::reveal(&path) {
                RESULT::OK
            } else {
                RESULT::CANCEL
            }
        }
        Ok(None) => error(ufb::Error::InvalidValue),
        Err(err) => error(err),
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
pub extern "C" fn ufb_save_options_set_filters(
    ptr: *mut SaveOptions,
    filters_ptr: *const RawFilterIn,
    filters_len: u32,
) -> RESULT {
    let options = unsafe { &mut *ptr };

    match unsafe { read_raw_filters(filters_ptr, filters_len) } {
        Ok(value) => {
            options.filters = value;
            RESULT::OK
        }
        Err(err) => error(err),
    }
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
    value: RawStringIn,
) -> RESULT {
    let options = unsafe { &mut *ptr };

    match unsafe { read_raw_path_input(&value) } {
        Ok(value) => {
            options.initial_path = value;
            RESULT::OK
        }
        Err(err) => error(err),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn ufb_save_options_set_filename(
    ptr: *mut SaveOptions,
    value: RawStringIn,
) -> RESULT {
    let options = unsafe { &mut *ptr };

    match unsafe { read_raw_string_input(&value) } {
        Ok(value) => {
            options.filename = value;
            RESULT::OK
        }
        Err(err) => error(err),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn ufb_save_options_set_title(ptr: *mut SaveOptions, value: RawStringIn) -> RESULT {
    let options = unsafe { &mut *ptr };

    match unsafe { read_raw_string_input(&value) } {
        Ok(value) => {
            options.title = value;
            RESULT::OK
        }
        Err(err) => error(err),
    }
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
pub extern "C" fn ufb_open_options_set_filters(
    ptr: *mut OpenOptions,
    filters_ptr: *const RawFilterIn,
    filters_len: u32,
) -> RESULT {
    let options = unsafe { &mut *ptr };

    match unsafe { read_raw_filters(filters_ptr, filters_len) } {
        Ok(value) => {
            options.filters = value;
            RESULT::OK
        }
        Err(err) => error(err),
    }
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
    value: RawStringIn,
) -> RESULT {
    let options = unsafe { &mut *ptr };

    match unsafe { read_raw_path_input(&value) } {
        Ok(value) => {
            options.initial_path = value;
            RESULT::OK
        }
        Err(err) => error(err),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn ufb_open_options_set_filename(
    ptr: *mut OpenOptions,
    value: RawStringIn,
) -> RESULT {
    let options = unsafe { &mut *ptr };

    match unsafe { read_raw_string_input(&value) } {
        Ok(value) => {
            options.filename = value;
            RESULT::OK
        }
        Err(err) => error(err),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn ufb_open_options_set_title(ptr: *mut OpenOptions, value: RawStringIn) -> RESULT {
    let options = unsafe { &mut *ptr };

    match unsafe { read_raw_string_input(&value) } {
        Ok(value) => {
            options.title = value;
            RESULT::OK
        }
        Err(err) => error(err),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn ufb_open_options_free(ptr: *mut OpenOptions) {
    unsafe {
        drop(Box::from_raw(ptr));
    }
}

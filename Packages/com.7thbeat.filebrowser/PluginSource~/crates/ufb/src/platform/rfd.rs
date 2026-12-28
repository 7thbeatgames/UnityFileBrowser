use crate::{Platform, platform::CommonOptions};

#[derive(Debug)]
pub struct RfdPlatformImpl;

fn create_dialog(options: &CommonOptions) -> rfd::FileDialog {
    let mut dialog = rfd::FileDialog::new();

    if let Some(title) = options.title {
        dialog = dialog.set_title(title);
    }
    if let Some(initial_path) = options.initial_path {
        dialog = dialog.set_directory(initial_path);
    }
    dialog = dialog.set_can_create_directories(options.can_create_directories);

    if let Some(filters) = options.filters {
        for filter in filters {
            dialog = dialog.add_filter(&filter.name, &filter.ext);
        }
    }

    #[cfg(windows)]
    {
        if let Some(hwnd) = windows::get_windows_hwnd() {
            dialog = dialog.set_parent(&windows::WindowsWindowParent { hwnd });
        }
    }

    dialog
}

fn create_open_dialog(open: &super::OpenOptions) -> rfd::FileDialog {
    let mut dialog = create_dialog(&CommonOptions {
        title: &open.title,
        initial_path: &open.initial_path,
        filters: &open.filters,
        can_create_directories: open.can_create_directories,
    });

    if let Some(filename) = &open.filename {
        dialog = dialog.set_file_name(filename);
    }

    dialog
}

fn create_save_dialog(save: &super::SaveOptions) -> rfd::FileDialog {
    let dialog = create_dialog(&CommonOptions {
        title: &save.title,
        initial_path: &save.initial_path,
        filters: &save.filters,
        can_create_directories: save.can_create_directories,
    });

    dialog
}

impl Platform for RfdPlatformImpl {
    fn open(&self, open: &super::OpenOptions) -> crate::Result<Option<std::path::PathBuf>> {
        let dialog = create_open_dialog(open);
        Ok(if open.directory {
            dialog.pick_folder()
        } else {
            dialog.pick_file()
        })
    }

    fn open_multi(
        &self,
        open: &super::OpenOptions,
    ) -> crate::Result<Option<Vec<std::path::PathBuf>>> {
        let dialog = create_open_dialog(open);
        Ok(if open.directory {
            dialog.pick_folders()
        } else {
            dialog.pick_files()
        })
    }

    fn save(&self, save: &super::SaveOptions) -> crate::Result<Option<std::path::PathBuf>> {
        Ok(create_save_dialog(save).save_file())
    }
}

pub fn create() -> RfdPlatformImpl {
    RfdPlatformImpl
}

#[cfg(windows)]
mod windows {
    use raw_window_handle::{
        DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, RawWindowHandle,
        Win32WindowHandle, WindowHandle,
    };
    use std::num::NonZeroIsize;
    use windows::Win32::Foundation::{FALSE, HWND, LPARAM, TRUE};
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumChildWindows, EnumWindows, GetClassNameW, GetWindowThreadProcessId,
        InternalGetWindowText,
    };

    pub fn get_windows_hwnd() -> Option<HWND> {
        let mut value: Option<HWND> = None;

        unsafe {
            _ = EnumWindows(
                Some(enum_windows_callback),
                LPARAM(&mut value as *mut _ as isize),
            );
        }

        value
    }

    pub struct WindowsWindowParent {
        pub hwnd: HWND,
    }

    impl HasWindowHandle for WindowsWindowParent {
        fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
            let handle = Win32WindowHandle::new(NonZeroIsize::new(self.hwnd.0 as _).unwrap());
            let handle = RawWindowHandle::from(handle);
            Ok(unsafe { WindowHandle::borrow_raw(handle) })
        }
    }

    impl HasDisplayHandle for WindowsWindowParent {
        fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
            Ok(DisplayHandle::windows())
        }
    }

    unsafe extern "system" fn enum_windows_callback(
        hwnd: HWND,
        lparam: LPARAM,
    ) -> windows::core::BOOL {
        let value = unsafe { &mut *(lparam.0 as *mut Option<HWND>) };

        let pid = std::process::id();

        let mut window_pid = 0;

        unsafe { GetWindowThreadProcessId(hwnd, Some(&mut window_pid)) };

        if pid != window_pid {
            return TRUE;
        }

        let mut buf: [u16; 512] = [0; 512];
        let len = unsafe { GetClassNameW(hwnd, &mut buf) };
        let window_class = String::from_utf16_lossy(&buf[..len as usize]);

        if window_class == "UnityWndClass" {
            *value = Some(hwnd);
            return FALSE;
        }

        if window_class == "UnityContainerWndClass" {
            _ = unsafe { EnumChildWindows(Some(hwnd), Some(enum_windows_callback), lparam) };
            if value.is_some() {
                return FALSE;
            }
            return TRUE;
        }

        if window_class == "UnityGUIViewWndClass" {
            let len = unsafe { InternalGetWindowText(hwnd, &mut buf) };
            let internal_text = String::from_utf16_lossy(&buf[..len as usize]);

            if internal_text == "UnityEditor.GameView" {
                *value = Some(hwnd);
                return FALSE;
            }
        }

        TRUE
    }
}

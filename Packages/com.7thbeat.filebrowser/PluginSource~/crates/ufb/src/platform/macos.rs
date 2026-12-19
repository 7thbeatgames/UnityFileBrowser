use std::{ops::Deref, path::PathBuf};

use block2::RcBlock;
use objc2::{MainThreadMarker, MainThreadOnly, msg_send, rc::Retained};
use objc2_app_kit::{NSApplication, NSOpenPanel, NSSavePanel};
use objc2_foundation::{NSArray, NSString, NSURL};
use objc2_uniform_type_identifiers::UTType;

use crate::platform::Platform;

#[derive(Debug)]
pub struct MacosPlatformImpl;

fn configure_save_panel(panel: &NSSavePanel, opt: &super::CommonOptions) {
    panel.setCanCreateDirectories(opt.can_create_directories);
    if let Some(title) = opt.title {
        panel.setTitle(Some(&NSString::from_str(title)));
    }
    if let Some(path) = opt.initial_path {
        panel.setDirectoryURL(NSURL::from_file_path(path).as_deref());
    }
    if let Some(filters) = opt.filters {
        let types = filters
            .iter()
            .flat_map(|x| {
                x.ext
                    .iter()
                    .filter_map(|ext| UTType::typeWithFilenameExtension(&NSString::from_str(ext)))
            })
            .collect::<Vec<_>>();
        let types = NSArray::from_retained_slice(&types);
        unsafe {
            let _: () = msg_send![panel, setAllowedContentTypes: types.deref()];
        }
    }
}

fn run_open_panel<C>(
    open: &super::OpenOptions,
    configure: C,
) -> crate::Result<Option<Retained<NSOpenPanel>>>
where
    C: FnOnce(&NSOpenPanel),
{
    let mtm = MainThreadMarker::new().ok_or(crate::Error::NotInMainThread)?;
    let app = NSApplication::sharedApplication(mtm);

    let main_window = app.mainWindow().ok_or(crate::Error::MainWindowNotFound)?;
    let panel = NSOpenPanel::init(NSOpenPanel::alloc(mtm));
    configure_save_panel(
        &panel,
        &super::CommonOptions {
            title: &open.title,
            initial_path: &open.initial_path,
            filters: &open.filters,
            can_create_directories: open.can_create_directories,
        },
    );
    if let Some(title) = &open.filename {
        panel.setNameFieldStringValue(&NSString::from_str(title));
    }
    panel.setCanChooseFiles(!open.directory);
    panel.setCanChooseDirectories(open.directory);

    let handler = RcBlock::new({
        let app = app.clone();
        move |response| {
            app.stopModalWithCode(response);
        }
    });

    configure(&panel);

    panel.beginSheetModalForWindow_completionHandler(&main_window, &handler);

    let modal_response = app.runModalForWindow(&main_window);
    match modal_response {
        1 => Ok(Some(panel)), // OK
        0 => Ok(None),        // Cancel
        _ => Err(crate::Error::InvalidResponse),
    }
}

impl Platform for MacosPlatformImpl {
    fn open(&self, open: &super::OpenOptions) -> crate::Result<Option<PathBuf>> {
        let Some(panel) = run_open_panel(open, |_| {})? else {
            return Ok(None);
        };
        Ok(panel.URL().and_then(|x| x.to_file_path()))
    }

    fn open_multi(&self, open: &super::OpenOptions) -> crate::Result<Option<Vec<PathBuf>>> {
        let Some(panel) = run_open_panel(open, |opener| {
            opener.setAllowsMultipleSelection(true);
        })?
        else {
            return Ok(None);
        };
        Ok(Some(
            panel
                .URLs()
                .into_iter()
                .filter_map(|x| x.to_file_path())
                .collect(),
        ))
    }

    fn save(&self, save: &super::SaveOptions) -> crate::Result<Option<PathBuf>> {
        let mtm = MainThreadMarker::new().ok_or(crate::Error::NotInMainThread)?;
        let app = NSApplication::sharedApplication(mtm);

        let main_window = app.mainWindow().ok_or(crate::Error::MainWindowNotFound)?;
        let panel = NSSavePanel::init(NSSavePanel::alloc(mtm));
        configure_save_panel(
            &panel,
            &super::CommonOptions {
                title: &save.title,
                initial_path: &save.initial_path,
                filters: &save.filters,
                can_create_directories: save.can_create_directories,
            },
        );

        let handler = RcBlock::new({
            let app = app.clone();
            move |response| {
                app.stopModalWithCode(response);
            }
        });

        panel.beginSheetModalForWindow_completionHandler(&main_window, &handler);

        let modal_response = app.runModalForWindow(&main_window);

        match modal_response {
            1 => {}               // OK
            0 => return Ok(None), // Cancel
            _ => return Err(crate::Error::InvalidResponse),
        }

        Ok(panel.URL().and_then(|x| x.to_file_path()))
    }
}

pub fn create() -> MacosPlatformImpl {
    static REGISTER: std::sync::Once = std::sync::Once::new();
    REGISTER.call_once(|| {
        use objc2_foundation::{
            NSBundle, NSDictionary, NSNumber, NSString, NSUserDefaults, ns_string,
        };

        let is_unity_editor = NSBundle::mainBundle()
            .bundleIdentifier()
            .is_some_and(|id| id.to_string().starts_with("com.unity3d.UnityEditor"));
        let is_sandboxed = std::env::var_os("APP_SANDBOX_CONTAINER_ID").is_some();

        if !is_unity_editor && !is_sandboxed {
            let no = NSNumber::new_bool(false);
            let dict = NSDictionary::<NSString, objc2::runtime::AnyObject>::from_slices(
                &[ns_string!("NSUseRemoteSavePanel")],
                &[no.as_ref()],
            );
            unsafe { NSUserDefaults::standardUserDefaults().registerDefaults(&dict) }
        }
    });

    MacosPlatformImpl
}

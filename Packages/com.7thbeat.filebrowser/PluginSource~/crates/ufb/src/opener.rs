use std::path::Path;

pub fn reveal(path: &Path) -> bool {
    opener::reveal(path).is_ok()
}

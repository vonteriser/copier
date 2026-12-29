//! COPIER core: everything that does not need a window or a clipboard.
pub mod content_type;
pub mod diff;
pub mod history;
pub mod settings;

pub use content_type::{Detection, Kind};
pub use history::{Capture, Collection, Error, Item, ItemDetail, Prepared, Query, Store};
pub use settings::Settings;

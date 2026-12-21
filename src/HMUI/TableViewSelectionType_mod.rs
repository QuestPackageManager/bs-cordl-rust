use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+TableViewSelectionType")]
cordl_type! {
    #[il2cpp("HMUI", "TableViewSelectionType")]
    enum TableViewSelectionType: i32 {
        DeselectableSingle = 3i32,
        Multiple = 2i32,
        None = 0i32,
        Single = 1i32,
    }
}

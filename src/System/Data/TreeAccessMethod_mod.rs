use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+TreeAccessMethod")]
cordl_type! {
    #[il2cpp("System.Data", "TreeAccessMethod")]
    enum TreeAccessMethod: i32 {
        INDEX_ONLY = 2i32,
        KEY_SEARCH_AND_INDEX = 1i32,
    }
}

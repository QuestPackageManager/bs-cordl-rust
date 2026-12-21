use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+SearchOption")]
cordl_type! {
    #[il2cpp("System.IO", "SearchOption")]
    enum SearchOption: i32 {
        AllDirectories = 1i32,
        TopDirectoryOnly = 0i32,
    }
}

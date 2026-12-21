use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+SearchTarget")]
cordl_type! {
    #[il2cpp("System.IO", "SearchTarget")]
    enum SearchTarget: i32 {
        Both = 3i32,
        Directories = 2i32,
        Files = 1i32,
    }
}

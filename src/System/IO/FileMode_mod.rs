use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+FileMode")]
cordl_type! {
    #[il2cpp("System.IO", "FileMode")]
    enum FileMode: i32 {
        Append = 6i32,
        Create = 2i32,
        CreateNew = 1i32,
        Open = 3i32,
        OpenOrCreate = 4i32,
        Truncate = 5i32,
    }
}

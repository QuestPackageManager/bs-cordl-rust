use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+FileShare")]
cordl_type! {
    #[il2cpp("System.IO", "FileShare")]
    enum FileShare: i32 {
        Delete = 4i32,
        Inheritable = 16i32,
        None = 0i32,
        Read = 1i32,
        ReadWrite = 3i32,
        Write = 2i32,
    }
}

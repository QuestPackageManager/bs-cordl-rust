use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+FileAccess")]
cordl_type! {
    #[il2cpp("System.IO", "FileAccess")]
    enum FileAccess: i32 {
        Read = 1i32,
        ReadWrite = 3i32,
        Write = 2i32,
    }
}

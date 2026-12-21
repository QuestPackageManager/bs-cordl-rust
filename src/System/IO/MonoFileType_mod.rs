use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+MonoFileType")]
cordl_type! {
    #[il2cpp("System.IO", "MonoFileType")]
    enum MonoFileType: i32 {
        Char = 2i32,
        Disk = 1i32,
        Pipe = 3i32,
        Remote = 32768i32,
        Unknown = 0i32,
    }
}

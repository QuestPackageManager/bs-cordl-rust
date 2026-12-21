use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+IO+LowLevel+Unsafe+FileState")]
cordl_type! {
    #[il2cpp("Unity.IO.LowLevel.Unsafe", "FileState")]
    enum FileState: i32 {
        Absent = 0i32,
        Exists = 1i32,
    }
}

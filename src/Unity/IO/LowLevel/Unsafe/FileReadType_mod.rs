use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+IO+LowLevel+Unsafe+FileReadType")]
cordl_type! {
    #[il2cpp("Unity.IO.LowLevel.Unsafe", "FileReadType")]
    enum FileReadType: i32 {
        Async = 1i32,
        Sync = 0i32,
    }
}

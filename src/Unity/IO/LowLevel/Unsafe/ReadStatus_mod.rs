use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+IO+LowLevel+Unsafe+ReadStatus")]
cordl_type! {
    #[il2cpp("Unity.IO.LowLevel.Unsafe", "ReadStatus")]
    enum ReadStatus: i32 {
        Canceled = 5i32,
        Complete = 0i32,
        Failed = 2i32,
        InProgress = 1i32,
        Truncated = 4i32,
    }
}

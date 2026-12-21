use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+IO+LowLevel+Unsafe+ProcessingState")]
cordl_type! {
    #[il2cpp("Unity.IO.LowLevel.Unsafe", "ProcessingState")]
    enum ProcessingState: i32 {
        Canceled = 5i32,
        Completed = 3i32,
        Failed = 4i32,
        InQueue = 1i32,
        Reading = 2i32,
        Unknown = 0i32,
    }
}

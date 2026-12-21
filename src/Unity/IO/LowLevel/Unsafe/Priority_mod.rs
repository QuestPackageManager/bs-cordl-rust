use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+IO+LowLevel+Unsafe+Priority")]
cordl_type! {
    #[il2cpp("Unity.IO.LowLevel.Unsafe", "Priority")]
    enum Priority: i32 {
        PriorityHigh = 1i32,
        PriorityLow = 0i32,
    }
}

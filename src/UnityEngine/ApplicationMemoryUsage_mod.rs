use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ApplicationMemoryUsage")]
cordl_type! {
    #[il2cpp("UnityEngine", "ApplicationMemoryUsage")]
    enum ApplicationMemoryUsage: i32 {
        Critical = 4i32,
        High = 3i32,
        Low = 1i32,
        Medium = 2i32,
        Unknown = 0i32,
    }
}

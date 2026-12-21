use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+PerformanceBottleneck")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "PerformanceBottleneck")]
    enum PerformanceBottleneck: i32 {
        Balanced = 4i32,
        CPU = 2i32,
        GPU = 3i32,
        Indeterminate = 0i32,
        PresentLimited = 1i32,
    }
}

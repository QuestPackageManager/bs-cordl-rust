use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DistanceMetric")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DistanceMetric")]
    enum DistanceMetric: i32 {
        CustomAxis = 2i32,
        Orthographic = 1i32,
        Perspective = 0i32,
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Experimental+Rendering+RayTracingMode")]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.Rendering", "RayTracingMode")]
    enum RayTracingMode: i32 {
        DynamicGeometry = 3i32,
        DynamicGeometryManualUpdate = 4i32,
        DynamicTransform = 2i32,
        Off = 0i32,
        Static = 1i32,
    }
}

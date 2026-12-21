use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+RayTracingBackend")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "RayTracingBackend")]
    enum RayTracingBackend: i32 {
        Compute = 1i32,
        Hardware = 0i32,
    }
}

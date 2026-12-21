use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+RayQueryType")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RadeonRays", "RayQueryType")]
    enum RayQueryType: i32 {
        AnyHit = 1i32,
        ClosestHit = 0i32,
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+BuildFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "BuildFlags")]
    enum BuildFlags: i32 {
        MinimizeMemory = 4i32,
        None = 0i32,
        PreferFastBuild = 2i32,
        PreferFastTrace = 1i32,
    }
}

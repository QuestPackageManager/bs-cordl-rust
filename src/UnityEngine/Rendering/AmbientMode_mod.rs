use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+AmbientMode")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "AmbientMode")]
    enum AmbientMode: i32 {
        Custom = 4i32,
        Flat = 3i32,
        Skybox = 0i32,
        Trilight = 1i32,
    }
}

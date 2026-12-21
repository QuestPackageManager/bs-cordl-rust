use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+RenderingMode")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "RenderingMode")]
    enum RenderingMode: i32 {
        Deferred = 1i32,
        DeferredPlus = 3i32,
        Forward = 0i32,
        ForwardPlus = 2i32,
    }
}

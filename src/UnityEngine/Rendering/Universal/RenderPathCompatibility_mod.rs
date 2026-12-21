use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+RenderPathCompatibility")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "RenderPathCompatibility")]
    enum RenderPathCompatibility: i32 {
        All = 15i32,
        Deferred = 2i32,
        DeferredPlus = 8i32,
        Forward = 1i32,
        ForwardPlus = 4i32,
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderTextureParameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RenderTextureParameter", feature = "UnityEngine+Rendering+RenderTextureParameter")]
    class RenderTextureParameter: crate::UnityEngine::Rendering::VolumeParameter_1<__il::Gc<crate::UnityEngine::RenderTexture>> {
        methods {
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(value: __il::Gc<crate::UnityEngine::RenderTexture>, overrideState: bool);
            inst fn _ctor(value: __il::Gc<crate::UnityEngine::RenderTexture>, overrideState: bool) = ".ctor";
        }
    }
}

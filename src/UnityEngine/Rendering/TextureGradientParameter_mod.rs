use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+TextureGradientParameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "TextureGradientParameter", feature = "UnityEngine+Rendering+TextureGradientParameter")]
    class TextureGradientParameter: crate::UnityEngine::Rendering::VolumeParameter_1<__il::Gc<crate::UnityEngine::Rendering::TextureGradient>> {
        methods {
            ctor fn New(value: __il::Gc<crate::UnityEngine::Rendering::TextureGradient>, overrideState: bool);
            virtual(11) fn Release();
            inst fn _ctor(value: __il::Gc<crate::UnityEngine::Rendering::TextureGradient>, overrideState: bool) = ".ctor";
        }
    }
}

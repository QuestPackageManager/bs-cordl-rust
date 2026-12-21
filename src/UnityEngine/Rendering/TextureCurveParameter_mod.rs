use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+TextureCurveParameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "TextureCurveParameter", feature = "UnityEngine+Rendering+TextureCurveParameter")]
    class TextureCurveParameter: crate::UnityEngine::Rendering::VolumeParameter_1<__il::Gc<crate::UnityEngine::Rendering::TextureCurve>> {
        methods {
            ctor fn New(value: __il::Gc<crate::UnityEngine::Rendering::TextureCurve>, overrideState: bool);
            virtual(11) fn Release();
            inst fn _ctor(value: __il::Gc<crate::UnityEngine::Rendering::TextureCurve>, overrideState: bool) = ".ctor";
        }
    }
}

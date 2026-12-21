use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+NoInterpVector4Parameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "NoInterpVector4Parameter", feature = "UnityEngine+Rendering+NoInterpVector4Parameter")]
    class NoInterpVector4Parameter: crate::UnityEngine::Rendering::VolumeParameter_1<crate::UnityEngine::Vector4> {
        methods {
            ctor fn New(value: crate::UnityEngine::Vector4, overrideState: bool);
            inst fn _ctor(value: crate::UnityEngine::Vector4, overrideState: bool) = ".ctor";
        }
    }
}

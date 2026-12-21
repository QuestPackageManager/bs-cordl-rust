use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Vector4Parameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "Vector4Parameter", feature = "UnityEngine+Rendering+Vector4Parameter")]
    class Vector4Parameter: crate::UnityEngine::Rendering::VolumeParameter_1<crate::UnityEngine::Vector4> {
        methods {
            virtual(16) fn Interp(from: crate::UnityEngine::Vector4, to: crate::UnityEngine::Vector4, t: f32);
            ctor fn New(value: crate::UnityEngine::Vector4, overrideState: bool);
            inst fn _ctor(value: crate::UnityEngine::Vector4, overrideState: bool) = ".ctor";
        }
    }
}

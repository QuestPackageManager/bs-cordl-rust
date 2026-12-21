use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Vector2Parameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "Vector2Parameter", feature = "UnityEngine+Rendering+Vector2Parameter")]
    class Vector2Parameter: crate::UnityEngine::Rendering::VolumeParameter_1<crate::UnityEngine::Vector2> {
        methods {
            virtual(16) fn Interp(from: crate::UnityEngine::Vector2, to: crate::UnityEngine::Vector2, t: f32);
            ctor fn New(value: crate::UnityEngine::Vector2, overrideState: bool);
            inst fn _ctor(value: crate::UnityEngine::Vector2, overrideState: bool) = ".ctor";
        }
    }
}

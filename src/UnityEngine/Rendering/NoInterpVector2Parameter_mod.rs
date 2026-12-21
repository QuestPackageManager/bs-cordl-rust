use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+NoInterpVector2Parameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "NoInterpVector2Parameter", feature = "UnityEngine+Rendering+NoInterpVector2Parameter")]
    class NoInterpVector2Parameter: crate::UnityEngine::Rendering::VolumeParameter_1<crate::UnityEngine::Vector2> {
        methods {
            ctor fn New(value: crate::UnityEngine::Vector2, overrideState: bool);
            inst fn _ctor(value: crate::UnityEngine::Vector2, overrideState: bool) = ".ctor";
        }
    }
}

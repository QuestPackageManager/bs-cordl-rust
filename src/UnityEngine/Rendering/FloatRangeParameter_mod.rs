use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+FloatRangeParameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "FloatRangeParameter", feature = "UnityEngine+Rendering+FloatRangeParameter")]
    class FloatRangeParameter: crate::UnityEngine::Rendering::VolumeParameter_1<crate::UnityEngine::Vector2>, fields_at = 0x1c {
        fields {
            pub min: f32,
            pub max: f32,
        }
        methods {
            virtual(16) fn Interp(from: crate::UnityEngine::Vector2, to: crate::UnityEngine::Vector2, t: f32);
            ctor fn New(value: crate::UnityEngine::Vector2, min: f32, max: f32, overrideState: bool);
            inst fn _ctor(value: crate::UnityEngine::Vector2, min: f32, max: f32, overrideState: bool) = ".ctor";
            virtual(14) fn get_value() -> crate::UnityEngine::Vector2;
            virtual(15) fn set_value(value: crate::UnityEngine::Vector2);
        }
    }
}

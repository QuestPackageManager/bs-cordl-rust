use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+NoInterpMaxFloatParameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "NoInterpMaxFloatParameter", feature = "UnityEngine+Rendering+NoInterpMaxFloatParameter")]
    class NoInterpMaxFloatParameter: crate::UnityEngine::Rendering::VolumeParameter_1<f32> {
        fields {
            pub max: f32,
        }
        methods {
            ctor fn New(value: f32, max: f32, overrideState: bool);
            inst fn _ctor(value: f32, max: f32, overrideState: bool) = ".ctor";
            virtual(14) fn get_value() -> f32;
            virtual(15) fn set_value(value: f32);
        }
    }
}

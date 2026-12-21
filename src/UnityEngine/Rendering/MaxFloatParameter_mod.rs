use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+MaxFloatParameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "MaxFloatParameter", feature = "UnityEngine+Rendering+MaxFloatParameter")]
    class MaxFloatParameter: crate::UnityEngine::Rendering::FloatParameter {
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

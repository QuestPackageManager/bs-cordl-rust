use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ClampedIntParameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ClampedIntParameter", feature = "UnityEngine+Rendering+ClampedIntParameter")]
    class ClampedIntParameter: crate::UnityEngine::Rendering::IntParameter {
        fields {
            pub min: i32,
            pub max: i32,
        }
        methods {
            ctor fn New(value: i32, min: i32, max: i32, overrideState: bool);
            inst fn _ctor(value: i32, min: i32, max: i32, overrideState: bool) = ".ctor";
            virtual(14) fn get_value() -> i32;
            virtual(15) fn set_value(value: i32);
        }
    }
}

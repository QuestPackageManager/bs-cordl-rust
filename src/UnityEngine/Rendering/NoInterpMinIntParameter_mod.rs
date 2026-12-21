use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+NoInterpMinIntParameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "NoInterpMinIntParameter", feature = "UnityEngine+Rendering+NoInterpMinIntParameter")]
    class NoInterpMinIntParameter: crate::UnityEngine::Rendering::VolumeParameter_1<i32> {
        fields {
            pub min: i32,
        }
        methods {
            ctor fn New(value: i32, min: i32, overrideState: bool);
            inst fn _ctor(value: i32, min: i32, overrideState: bool) = ".ctor";
            virtual(14) fn get_value() -> i32;
            virtual(15) fn set_value(value: i32);
        }
    }
}

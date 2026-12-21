use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+NoInterpColorParameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "NoInterpColorParameter", feature = "UnityEngine+Rendering+NoInterpColorParameter")]
    class NoInterpColorParameter: crate::UnityEngine::Rendering::VolumeParameter_1<crate::UnityEngine::Color>, fields_at = 0x24 {
        fields {
            pub hdr: bool,
            pub showAlpha: bool,
            pub showEyeDropper: bool,
        }
        methods {
            ctor fn New_Color__cordl_bool0(value: crate::UnityEngine::Color, overrideState: bool);
            ctor fn New__cordl_bool__cordl_bool__cordl_bool1(value: crate::UnityEngine::Color, hdr: bool, showAlpha: bool, showEyeDropper: bool, overrideState: bool);
            inst fn _ctor_Color__cordl_bool0(value: crate::UnityEngine::Color, overrideState: bool) = ".ctor";
            inst fn _ctor__cordl_bool__cordl_bool__cordl_bool1(value: crate::UnityEngine::Color, hdr: bool, showAlpha: bool, showEyeDropper: bool, overrideState: bool) = ".ctor";
        }
    }
}

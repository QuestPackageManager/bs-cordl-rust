use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrFovf")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrFovf", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrFovf")]
    struct XrFovf {
        fields {
            pub AngleLeft: f32,
            pub AngleRight: f32,
            pub AngleUp: f32,
            pub AngleDown: f32,
        }
        methods {
            inst fn _ctor(angleLeft: f32, angleRight: f32, angleUp: f32, angleDown: f32) = ".ctor";
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrVector2f")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrVector2f", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrVector2f")]
    struct XrVector2f {
        fields {
            pub X: f32,
            pub Y: f32,
        }
        methods {
            inst fn _ctor_Vector2_1(value: crate::UnityEngine::Vector2) = ".ctor";
            inst fn _ctor_f32_f32_0(x: f32, y: f32) = ".ctor";
        }
    }
}

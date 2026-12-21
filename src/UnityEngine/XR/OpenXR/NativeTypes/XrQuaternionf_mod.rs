use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrQuaternionf")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrQuaternionf", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrQuaternionf")]
    struct XrQuaternionf {
        fields {
            pub X: f32,
            pub Y: f32,
            pub Z: f32,
            pub W: f32,
        }
        methods {
            inst fn _ctor_Quaternion1(quaternion: crate::UnityEngine::Quaternion) = ".ctor";
            inst fn _ctor_f32_f32_f32_f32_0(x: f32, y: f32, z: f32, w: f32) = ".ctor";
        }
    }
}

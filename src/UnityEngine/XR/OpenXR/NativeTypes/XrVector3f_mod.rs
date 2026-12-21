use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrVector3f")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrVector3f", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrVector3f")]
    struct XrVector3f {
        fields {
            pub X: f32,
            pub Y: f32,
            pub Z: f32,
        }
        methods {
            inst fn _ctor_Vector3_1(value: crate::UnityEngine::Vector3) = ".ctor";
            inst fn _ctor_f32_f32_f32_0(x: f32, y: f32, z: f32) = ".ctor";
        }
    }
}

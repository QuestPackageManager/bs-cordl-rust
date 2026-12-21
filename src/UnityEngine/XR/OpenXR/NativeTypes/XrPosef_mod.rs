use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrPosef")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrPosef", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrPosef")]
    struct XrPosef {
        fields {
            pub Orientation: crate::UnityEngine::XR::OpenXR::NativeTypes::XrQuaternionf,
            pub Position: crate::UnityEngine::XR::OpenXR::NativeTypes::XrVector3f,
        }
        methods {
            inst fn _ctor(vec3: crate::UnityEngine::Vector3, quaternion: crate::UnityEngine::Quaternion) = ".ctor";
        }
    }
}

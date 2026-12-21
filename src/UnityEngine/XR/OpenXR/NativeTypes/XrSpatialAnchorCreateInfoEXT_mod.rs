use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrSpatialAnchorCreateInfoEXT")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrSpatialAnchorCreateInfoEXT", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrSpatialAnchorCreateInfoEXT")]
    struct XrSpatialAnchorCreateInfoEXT {
        fields {
            pub _type_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType,
            pub _next_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _baseSpace_k__BackingField: u64,
            pub _time_k__BackingField: i64,
            pub _pose_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrPosef,
        }
        methods {
            inst fn _ctor_Il2CppObject_u64_i64_Vector3_Quaternion2(next: __il::Gc<__il::Il2CppObject>, baseSpace: u64, _cordl_time: i64, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion) = ".ctor";
            inst fn _ctor_Il2CppObject_u64_i64_XrPosef0(next: __il::Gc<__il::Il2CppObject>, baseSpace: u64, _cordl_time: i64, pose: crate::UnityEngine::XR::OpenXR::NativeTypes::XrPosef) = ".ctor";
            inst fn _ctor_u64_i64_Vector3_Quaternion3(baseSpace: u64, _cordl_time: i64, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion) = ".ctor";
            inst fn _ctor_u64_i64_XrPosef1(baseSpace: u64, _cordl_time: i64, pose: crate::UnityEngine::XR::OpenXR::NativeTypes::XrPosef) = ".ctor";
            inst fn get_baseSpace() -> u64;
            inst fn get_next() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_pose() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrPosef;
            inst fn get_time() -> i64;
            inst fn get_type() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType;
        }
    }
}

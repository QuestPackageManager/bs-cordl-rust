use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrCreateSpatialDiscoverySnapshotCompletionInfoEXT"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrCreateSpatialDiscoverySnapshotCompletionInfoEXT", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrCreateSpatialDiscoverySnapshotCompletionInfoEXT")]
    struct XrCreateSpatialDiscoverySnapshotCompletionInfoEXT {
        fields {
            pub _type_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType,
            pub _next_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _baseSpace_k__BackingField: u64,
            pub _time_k__BackingField: i64,
            pub _future_k__BackingField: u64,
        }
        methods {
            inst fn _ctor_Il2CppObject_u64_i64_u64_0(next: __il::Gc<__il::Il2CppObject>, baseSpace: u64, _cordl_time: i64, future: u64) = ".ctor";
            inst fn _ctor_u64_i64_u64_1(baseSpace: u64, _cordl_time: i64, future: u64) = ".ctor";
            inst fn get_baseSpace() -> u64;
            inst fn get_future() -> u64;
            inst fn get_next() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_time() -> i64;
            inst fn get_type() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType;
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrSpatialPersistenceDataEXT")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrSpatialPersistenceDataEXT", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrSpatialPersistenceDataEXT")]
    struct XrSpatialPersistenceDataEXT {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPersistenceDataEXT>,
        }
        fields {
            pub _persistUuid_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrUuid,
            pub _persistState_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPersistenceStateEXT,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_XrSpatialPersistenceDataEXT0(other: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPersistenceDataEXT) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(persistUuid: crate::UnityEngine::XR::OpenXR::NativeTypes::XrUuid, persistState: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPersistenceStateEXT) = ".ctor";
            inst fn get_persistState() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialPersistenceStateEXT;
            inst fn get_persistUuid() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrUuid;
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+ISpatialCapabilityConfiguration")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "ISpatialCapabilityConfiguration", feature = "UnityEngine+XR+OpenXR+NativeTypes+ISpatialCapabilityConfiguration")]
    interface ISpatialCapabilityConfiguration, contract = ISpatialCapabilityConfiguration_Methods {
        methods {
            virtual(2) fn get_capability() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpatialCapabilityEXT;
            virtual(3) fn get_enabledComponentCount() -> u32;
            virtual(4) fn get_enabledComponents() -> __il::Gc<__il::Il2CppObject>;
            virtual(1) fn get_next() -> __il::Gc<__il::Il2CppObject>;
            virtual(0) fn get_type() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType;
        }
    }
}

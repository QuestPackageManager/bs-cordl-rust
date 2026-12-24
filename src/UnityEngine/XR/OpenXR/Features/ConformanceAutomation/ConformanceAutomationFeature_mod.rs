use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+Features+ConformanceAutomation+ConformanceAutomationFeature"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features.ConformanceAutomation", "ConformanceAutomationFeature", feature = "UnityEngine+XR+OpenXR+Features+ConformanceAutomation+ConformanceAutomationFeature")]
    class ConformanceAutomationFeature: crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature, marker = UnityObject {
        consts {
            ExtLib: &'static str = "ConformanceAutomationExt";
            featureId: &'static str = "com.unity.openxr.feature.conformance";
        }
        methods {
            static fn ConformanceAutomationSetActive(interactionProfile: __il::Gc<__il::Il2CppString>, topLevelPath: __il::Gc<__il::Il2CppString>, isActive: bool) -> bool;
            static fn ConformanceAutomationSetBool(topLevelPath: __il::Gc<__il::Il2CppString>, inputSourcePath: __il::Gc<__il::Il2CppString>, state: bool) -> bool;
            static fn ConformanceAutomationSetFloat(topLevelPath: __il::Gc<__il::Il2CppString>, inputSourcePath: __il::Gc<__il::Il2CppString>, state: f32) -> bool;
            static fn ConformanceAutomationSetPose(topLevelPath: __il::Gc<__il::Il2CppString>, inputSourcePath: __il::Gc<__il::Il2CppString>, position: crate::UnityEngine::Vector3, orientation: crate::UnityEngine::Quaternion) -> bool;
            static fn ConformanceAutomationSetVec2(topLevelPath: __il::Gc<__il::Il2CppString>, inputSourcePath: __il::Gc<__il::Il2CppString>, state: crate::UnityEngine::Vector2) -> bool;
            static fn ConformanceAutomationSetVelocity(topLevelPath: __il::Gc<__il::Il2CppString>, inputSourcePath: __il::Gc<__il::Il2CppString>, linearValid: bool, linear: crate::UnityEngine::Vector3, angularValid: bool, angular: crate::UnityEngine::Vector3) -> bool;
            ctor fn New();
            virtual(9) fn OnInstanceCreate(instance: u64) -> bool;
            virtual(18) fn OnInstanceDestroy(xrInstance: u64);
            virtual(11) fn OnSessionCreate(xrSessionId: u64);
            virtual(17) fn OnSessionDestroy(xrSessionId: u64);
            inst fn _ctor() = ".ctor";
            static fn initialize(xrGetInstanceProcAddr: crate::System::IntPtr, xrInstance: u64);
            static fn xrSetInputDeviceActiveEXT(xrSession: u64, interactionProfile: u64, topLevelPath: u64, isActive: bool) -> bool;
            static fn xrSetInputDeviceLocationEXT(xrSession: u64, topLevelPath: u64, inputSourcePath: u64, space: u64, pose: crate::UnityEngine::XR::OpenXR::NativeTypes::XrPosef) -> bool;
            static fn xrSetInputDeviceStateBoolEXT(xrSession: u64, topLevelPath: u64, inputSourcePath: u64, state: bool) -> bool;
            static fn xrSetInputDeviceStateFloatEXT(xrSession: u64, topLevelPath: u64, inputSourcePath: u64, state: f32) -> bool;
            static fn xrSetInputDeviceStateVector2fEXT(xrSession: u64, topLevelPath: u64, inputSourcePath: u64, state: crate::UnityEngine::XR::OpenXR::NativeTypes::XrVector2f) -> bool;
            static fn xrSetInputDeviceVelocityUNITY(xrSession: u64, topLevelPath: u64, inputSourcePath: u64, linearValid: bool, linear: crate::UnityEngine::XR::OpenXR::NativeTypes::XrVector3f, angularValid: bool, angular: crate::UnityEngine::XR::OpenXR::NativeTypes::XrVector3f) -> bool;
        }
    }
}

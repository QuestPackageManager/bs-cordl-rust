use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+OpenXRUtility")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR", "OpenXRUtility", feature = "UnityEngine+XR+OpenXR+OpenXRUtility")]
    class OpenXRUtility: __il::Il2CppObject {
        consts {
            LibraryName: &'static str = "UnityOpenXR";
        }
        methods {
            static fn ComputePoseToWorldSpace(t: __il::Gc<crate::UnityEngine::Transform>, camera: __il::Gc<crate::UnityEngine::Camera>) -> crate::UnityEngine::Pose;
            static fn GetFirstDisplaySubsystem() -> __il::Gc<__il::Il2CppObject>;
            static fn Internal_GetUserPresence() -> bool;
            static fn Internal_IsSessionFocused() -> bool;
            static fn Inverse(p: crate::UnityEngine::Pose) -> crate::UnityEngine::Pose;
            static fn get_IsSessionFocused() -> bool;
            static fn get_IsUserPresent() -> bool;
        }
    }
}

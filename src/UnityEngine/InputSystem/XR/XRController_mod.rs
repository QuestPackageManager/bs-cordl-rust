use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+XR+XRController")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.XR", "XRController", feature = "UnityEngine+InputSystem+XR+XRController")]
    class XRController: crate::UnityEngine::InputSystem::TrackedDevice {
        methods {
            virtual(13) fn FinishSetup();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn get_leftHand() -> __il::Gc<crate::UnityEngine::InputSystem::XR::XRController>;
            static fn get_rightHand() -> __il::Gc<crate::UnityEngine::InputSystem::XR::XRController>;
        }
    }
}

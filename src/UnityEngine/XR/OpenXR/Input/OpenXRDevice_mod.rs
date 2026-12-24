use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+Input+OpenXRDevice")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Input", "OpenXRDevice", feature = "UnityEngine+XR+OpenXR+Input+OpenXRDevice")]
    class OpenXRDevice: crate::UnityEngine::InputSystem::InputDevice, contract = OpenXRDevice_Methods {
        methods {
            virtual(13) fn FinishSetup();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+XR+XRControllerWithRumble")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.XR", "XRControllerWithRumble", feature = "UnityEngine+InputSystem+XR+XRControllerWithRumble")]
    class XRControllerWithRumble: crate::UnityEngine::InputSystem::XR::XRController {
        methods {
            ctor fn New();
            inst fn SendImpulse(amplitude: f32, duration: f32);
            inst fn _ctor() = ".ctor";
        }
    }
}

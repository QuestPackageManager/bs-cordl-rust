use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+XR+OpenVR+ViveLighthouse")]
cordl_type! {
    #[il2cpp("Unity.XR.OpenVR", "ViveLighthouse", feature = "Unity+XR+OpenVR+ViveLighthouse")]
    class ViveLighthouse: crate::UnityEngine::InputSystem::TrackedDevice {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+XR+Oculus+Input+OculusTrackingReference")]
cordl_type! {
    #[il2cpp("Unity.XR.Oculus.Input", "OculusTrackingReference", feature = "Unity+XR+Oculus+Input+OculusTrackingReference")]
    class OculusTrackingReference: crate::UnityEngine::InputSystem::TrackedDevice {
        fields {
            pub _trackingState_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>,
            pub _isTracked_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
        }
        methods {
            virtual(13) fn FinishSetup();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_isTracked() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_trackingState() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>;
            inst fn set_isTracked(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_trackingState(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>);
        }
    }
}

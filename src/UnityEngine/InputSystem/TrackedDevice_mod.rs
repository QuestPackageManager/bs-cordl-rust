use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+TrackedDevice")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "TrackedDevice", feature = "UnityEngine+InputSystem+TrackedDevice")]
    class TrackedDevice: crate::UnityEngine::InputSystem::InputDevice {
        fields {
            pub _trackingState_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>,
            pub _isTracked_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _devicePosition_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>,
            pub _deviceRotation_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>,
        }
        methods {
            virtual(13) fn FinishSetup();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_devicePosition() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>;
            inst fn get_deviceRotation() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>;
            inst fn get_isTracked() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_trackingState() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>;
            inst fn set_devicePosition(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>);
            inst fn set_deviceRotation(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>);
            inst fn set_isTracked(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_trackingState(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>);
        }
    }
}

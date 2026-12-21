use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+XR+OpenVR+ViveTracker")]
cordl_type! {
    #[il2cpp("Unity.XR.OpenVR", "ViveTracker", feature = "Unity+XR+OpenVR+ViveTracker")]
    class ViveTracker: crate::UnityEngine::InputSystem::TrackedDevice {
        fields {
            pub _deviceVelocity_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>,
            pub _deviceAngularVelocity_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>,
        }
        methods {
            virtual(13) fn FinishSetup();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_deviceAngularVelocity() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>;
            inst fn get_deviceVelocity() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>;
            inst fn set_deviceAngularVelocity(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>);
            inst fn set_deviceVelocity(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>);
        }
    }
}

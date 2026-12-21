use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+XR+OpenVR+OpenVRHMD")]
cordl_type! {
    #[il2cpp("Unity.XR.OpenVR", "OpenVRHMD", feature = "Unity+XR+OpenVR+OpenVRHMD")]
    class OpenVRHMD: crate::UnityEngine::InputSystem::XR::XRHMD {
        fields {
            pub _deviceVelocity_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>,
            pub _deviceAngularVelocity_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>,
            pub _leftEyeVelocity_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>,
            pub _leftEyeAngularVelocity_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>,
            pub _rightEyeVelocity_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>,
            pub _rightEyeAngularVelocity_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>,
            pub _centerEyeVelocity_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>,
            pub _centerEyeAngularVelocity_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>,
        }
        methods {
            virtual(13) fn FinishSetup();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_centerEyeAngularVelocity() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>;
            inst fn get_centerEyeVelocity() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>;
            inst fn get_deviceAngularVelocity() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>;
            inst fn get_deviceVelocity() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>;
            inst fn get_leftEyeAngularVelocity() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>;
            inst fn get_leftEyeVelocity() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>;
            inst fn get_rightEyeAngularVelocity() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>;
            inst fn get_rightEyeVelocity() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>;
            inst fn set_centerEyeAngularVelocity(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>);
            inst fn set_centerEyeVelocity(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>);
            inst fn set_deviceAngularVelocity(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>);
            inst fn set_deviceVelocity(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>);
            inst fn set_leftEyeAngularVelocity(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>);
            inst fn set_leftEyeVelocity(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>);
            inst fn set_rightEyeAngularVelocity(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>);
            inst fn set_rightEyeVelocity(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>);
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+XR+Oculus+Input+GearVRTrackedController")]
cordl_type! {
    #[il2cpp("Unity.XR.Oculus.Input", "GearVRTrackedController", feature = "Unity+XR+Oculus+Input+GearVRTrackedController")]
    class GearVRTrackedController: crate::UnityEngine::InputSystem::XR::XRController {
        fields {
            pub _touchpad_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector2Control>,
            pub _trigger_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>,
            pub _back_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _triggerPressed_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _touchpadClicked_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _touchpadTouched_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _deviceAngularVelocity_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>,
            pub _deviceAcceleration_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>,
            pub _deviceAngularAcceleration_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>,
        }
        methods {
            virtual(13) fn FinishSetup();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_back() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_deviceAcceleration() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>;
            inst fn get_deviceAngularAcceleration() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>;
            inst fn get_deviceAngularVelocity() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>;
            inst fn get_touchpad() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector2Control>;
            inst fn get_touchpadClicked() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_touchpadTouched() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_trigger() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            inst fn get_triggerPressed() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn set_back(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_deviceAcceleration(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>);
            inst fn set_deviceAngularAcceleration(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>);
            inst fn set_deviceAngularVelocity(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>);
            inst fn set_touchpad(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector2Control>);
            inst fn set_touchpadClicked(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_touchpadTouched(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_trigger(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>);
            inst fn set_triggerPressed(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+Features+Interactions+ValveIndexControllerProfile"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features.Interactions", "ValveIndexControllerProfile", feature = "UnityEngine+XR+OpenXR+Features+Interactions+ValveIndexControllerProfile")]
    class ValveIndexControllerProfile: crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature, marker = UnityObject {
        consts {
            aim: &'static str = "/input/aim/pose";
            buttonA: &'static str = "/input/a/click";
            buttonATouch: &'static str = "/input/a/touch";
            buttonB: &'static str = "/input/b/click";
            buttonBTouch: &'static str = "/input/b/touch";
            featureId: &'static str = "com.unity.openxr.feature.input.valveindex";
            grip: &'static str = "/input/grip/pose";
            haptic: &'static str = "/output/haptic";
            kDeviceLocalizedName: &'static str = "Index Controller OpenXR";
            profile: &'static str = "/interaction_profiles/valve/index_controller";
            squeeze: &'static str = "/input/squeeze/value";
            squeezeForce: &'static str = "/input/squeeze/force";
            system: &'static str = "/input/system/click";
            systemTouch: &'static str = "/input/system/touch";
            thumbstick: &'static str = "/input/thumbstick";
            thumbstickClick: &'static str = "/input/thumbstick/click";
            thumbstickTouch: &'static str = "/input/thumbstick/touch";
            trackpad: &'static str = "/input/trackpad";
            trackpadForce: &'static str = "/input/trackpad/force";
            trackpadTouch: &'static str = "/input/trackpad/touch";
            trigger: &'static str = "/input/trigger/value";
            triggerClick: &'static str = "/input/trigger/click";
            triggerTouch: &'static str = "/input/trigger/touch";
        }
        types {
            #[cfg(feature = "UnityEngine+XR+OpenXR+Features+Interactions+ValveIndexControllerProfile+ValveIndexController")]
            pub ValveIndexController = crate::UnityEngine::XR::OpenXR::Features::Interactions::ValveIndexControllerProfile_ValveIndexController;
        }
        methods {
            virtual(33) fn GetDeviceLayoutName() -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            virtual(31) fn RegisterActionMapsWithRuntime();
            virtual(29) fn RegisterDeviceLayout();
            virtual(30) fn UnregisterDeviceLayout();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+Features+Interactions+ValveIndexControllerProfile+ValveIndexController"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features.Interactions", "ValveIndexControllerProfile/ValveIndexController", feature = "UnityEngine+XR+OpenXR+Features+Interactions+ValveIndexControllerProfile+ValveIndexController")]
    class ValveIndexControllerProfile_ValveIndexController: crate::UnityEngine::InputSystem::XR::XRControllerWithRumble {
        fields {
            pub _system_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _systemTouched_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _primaryButton_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _primaryTouched_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _secondaryButton_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _secondaryTouched_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _grip_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>,
            pub _gripPressed_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _gripForce_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>,
            pub _trigger_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>,
            pub _triggerPressed_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _triggerTouched_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _thumbstick_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector2Control>,
            pub _thumbstickClicked_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _thumbstickTouched_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _trackpad_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector2Control>,
            pub _trackpadTouched_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _trackpadForce_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>,
            pub _devicePose_k__BackingField: __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>,
            pub _pointer_k__BackingField: __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>,
            pub _isTracked_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _trackingState_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>,
            pub _devicePosition_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>,
            pub _deviceRotation_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>,
            pub _pointerPosition_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>,
            pub _pointerRotation_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>,
            pub _haptic_k__BackingField: __il::Gc<crate::UnityEngine::XR::OpenXR::Input::HapticControl>,
        }
        methods {
            virtual(13) fn FinishSetup();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_devicePose() -> __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>;
            inst fn get_devicePosition() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>;
            inst fn get_deviceRotation() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>;
            inst fn get_grip() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            inst fn get_gripForce() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            inst fn get_gripPressed() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_haptic() -> __il::Gc<crate::UnityEngine::XR::OpenXR::Input::HapticControl>;
            inst fn get_isTracked() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_pointer() -> __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>;
            inst fn get_pointerPosition() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>;
            inst fn get_pointerRotation() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>;
            inst fn get_primaryButton() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_primaryTouched() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_secondaryButton() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_secondaryTouched() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_system() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_systemTouched() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_thumbstick() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector2Control>;
            inst fn get_thumbstickClicked() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_thumbstickTouched() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_trackingState() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>;
            inst fn get_trackpad() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector2Control>;
            inst fn get_trackpadForce() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            inst fn get_trackpadTouched() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_trigger() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            inst fn get_triggerPressed() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_triggerTouched() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn set_devicePose(value: __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>);
            inst fn set_devicePosition(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>);
            inst fn set_deviceRotation(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>);
            inst fn set_grip(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>);
            inst fn set_gripForce(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>);
            inst fn set_gripPressed(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_haptic(value: __il::Gc<crate::UnityEngine::XR::OpenXR::Input::HapticControl>);
            inst fn set_isTracked(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_pointer(value: __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>);
            inst fn set_pointerPosition(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>);
            inst fn set_pointerRotation(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>);
            inst fn set_primaryButton(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_primaryTouched(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_secondaryButton(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_secondaryTouched(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_system(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_systemTouched(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_thumbstick(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector2Control>);
            inst fn set_thumbstickClicked(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_thumbstickTouched(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_trackingState(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>);
            inst fn set_trackpad(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector2Control>);
            inst fn set_trackpadForce(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>);
            inst fn set_trackpadTouched(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_trigger(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>);
            inst fn set_triggerPressed(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_triggerTouched(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+Features+Interactions+HandInteractionProfile")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features.Interactions", "HandInteractionProfile", feature = "UnityEngine+XR+OpenXR+Features+Interactions+HandInteractionProfile")]
    class HandInteractionProfile: crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature, marker = UnityObject {
        consts {
            aim: &'static str = "/input/aim/pose";
            extensionString: &'static str = "XR_EXT_hand_interaction";
            featureId: &'static str = "com.unity.openxr.feature.input.handinteraction";
            graspReady: &'static str = "/input/grasp_ext/ready_ext";
            graspValue: &'static str = "/input/grasp_ext/value";
            grip: &'static str = "/input/grip/pose";
            kDeviceLocalizedName: &'static str = "Hand Interaction OpenXR";
            pinch: &'static str = "/input/pinch_ext/pose";
            pinchReady: &'static str = "/input/pinch_ext/ready_ext";
            pinchValue: &'static str = "/input/pinch_ext/value";
            pointerActivateReady: &'static str = "/input/aim_activate_ext/ready_ext";
            pointerActivateValue: &'static str = "/input/aim_activate_ext/value";
            poke: &'static str = "/input/poke_ext/pose";
            profile: &'static str = "/interaction_profiles/ext/hand_interaction_ext";
        }
        types {
            #[cfg(feature = "UnityEngine+XR+OpenXR+Features+Interactions+HandInteractionProfile+HandInteraction")]
            pub HandInteraction = crate::UnityEngine::XR::OpenXR::Features::Interactions::HandInteractionProfile_HandInteraction;
        }
        methods {
            virtual(33) fn GetDeviceLayoutName() -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            virtual(9) fn OnInstanceCreate(instance: u64) -> bool;
            virtual(31) fn RegisterActionMapsWithRuntime();
            virtual(29) fn RegisterDeviceLayout();
            virtual(30) fn UnregisterDeviceLayout();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+Features+Interactions+HandInteractionProfile+HandInteraction"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features.Interactions", "HandInteractionProfile/HandInteraction", feature = "UnityEngine+XR+OpenXR+Features+Interactions+HandInteractionProfile+HandInteraction")]
    class HandInteractionProfile_HandInteraction: crate::UnityEngine::InputSystem::XR::XRController {
        fields {
            pub _devicePose_k__BackingField: __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>,
            pub _pointer_k__BackingField: __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>,
            pub _pokePose_k__BackingField: __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>,
            pub _pinchPose_k__BackingField: __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>,
            pub _pinchValue_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>,
            pub _pinchTouched_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _pinchReady_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _pointerActivateValue_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>,
            pub _pointerActivated_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _pointerActivateReady_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _graspValue_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>,
            pub _graspFirm_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _graspReady_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _isTracked_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _trackingState_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>,
            pub _devicePosition_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>,
            pub _deviceRotation_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>,
            pub _pointerPosition_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>,
            pub _pointerRotation_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>,
            pub _pokePosition_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>,
            pub _pokeRotation_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>,
            pub _pinchPosition_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>,
            pub _pinchRotation_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>,
        }
        methods {
            virtual(13) fn FinishSetup();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_devicePose() -> __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>;
            inst fn get_devicePosition() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>;
            inst fn get_deviceRotation() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>;
            inst fn get_graspFirm() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_graspReady() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_graspValue() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            inst fn get_isTracked() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_pinchPose() -> __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>;
            inst fn get_pinchPosition() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>;
            inst fn get_pinchReady() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_pinchRotation() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>;
            inst fn get_pinchTouched() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_pinchValue() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            inst fn get_pointer() -> __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>;
            inst fn get_pointerActivateReady() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_pointerActivateValue() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            inst fn get_pointerActivated() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_pointerPosition() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>;
            inst fn get_pointerRotation() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>;
            inst fn get_pokePose() -> __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>;
            inst fn get_pokePosition() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>;
            inst fn get_pokeRotation() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>;
            inst fn get_trackingState() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>;
            inst fn set_devicePose(value: __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>);
            inst fn set_devicePosition(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>);
            inst fn set_deviceRotation(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>);
            inst fn set_graspFirm(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_graspReady(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_graspValue(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>);
            inst fn set_isTracked(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_pinchPose(value: __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>);
            inst fn set_pinchPosition(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>);
            inst fn set_pinchReady(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_pinchRotation(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>);
            inst fn set_pinchTouched(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_pinchValue(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>);
            inst fn set_pointer(value: __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>);
            inst fn set_pointerActivateReady(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_pointerActivateValue(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>);
            inst fn set_pointerActivated(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_pointerPosition(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>);
            inst fn set_pointerRotation(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>);
            inst fn set_pokePose(value: __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>);
            inst fn set_pokePosition(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>);
            inst fn set_pokeRotation(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>);
            inst fn set_trackingState(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>);
        }
    }
}

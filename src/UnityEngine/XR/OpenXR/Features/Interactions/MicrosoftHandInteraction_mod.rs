use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+Features+Interactions+MicrosoftHandInteraction")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features.Interactions", "MicrosoftHandInteraction", feature = "UnityEngine+XR+OpenXR+Features+Interactions+MicrosoftHandInteraction")]
    class MicrosoftHandInteraction: crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature, marker = UnityObject {
        consts {
            aim: &'static str = "/input/aim/pose";
            extensionString: &'static str = "XR_MSFT_hand_interaction";
            featureId: &'static str = "com.unity.openxr.feature.input.handtracking";
            grip: &'static str = "/input/grip/pose";
            kDeviceLocalizedName: &'static str = "HoloLens Hand OpenXR";
            profile: &'static str = "/interaction_profiles/microsoft/hand_interaction";
            select: &'static str = "/input/select/value";
            squeeze: &'static str = "/input/squeeze/value";
        }
        types {
            #[cfg(feature = "UnityEngine+XR+OpenXR+Features+Interactions+MicrosoftHandInteraction+HoloLensHand")]
            pub HoloLensHand = crate::UnityEngine::XR::OpenXR::Features::Interactions::MicrosoftHandInteraction_HoloLensHand;
        }
        methods {
            virtual(33) fn GetDeviceLayoutName() -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            virtual(24) fn OnEnabledChange();
            virtual(31) fn RegisterActionMapsWithRuntime();
            virtual(29) fn RegisterDeviceLayout();
            virtual(30) fn UnregisterDeviceLayout();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+Features+Interactions+MicrosoftHandInteraction+HoloLensHand"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features.Interactions", "MicrosoftHandInteraction/HoloLensHand", feature = "UnityEngine+XR+OpenXR+Features+Interactions+MicrosoftHandInteraction+HoloLensHand")]
    class MicrosoftHandInteraction_HoloLensHand: crate::UnityEngine::InputSystem::XR::XRController {
        fields {
            pub _select_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>,
            pub _selectPressed_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _squeeze_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>,
            pub _squeezePressed_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _devicePose_k__BackingField: __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>,
            pub _pointer_k__BackingField: __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>,
            pub _isTracked_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _trackingState_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>,
            pub _devicePosition_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>,
            pub _deviceRotation_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>,
            pub _pointerPosition_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>,
            pub _pointerRotation_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>,
        }
        methods {
            virtual(13) fn FinishSetup();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_devicePose() -> __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>;
            inst fn get_devicePosition() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>;
            inst fn get_deviceRotation() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>;
            inst fn get_isTracked() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_pointer() -> __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>;
            inst fn get_pointerPosition() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>;
            inst fn get_pointerRotation() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>;
            inst fn get_select() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            inst fn get_selectPressed() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_squeeze() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            inst fn get_squeezePressed() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_trackingState() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>;
            inst fn set_devicePose(value: __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>);
            inst fn set_devicePosition(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>);
            inst fn set_deviceRotation(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>);
            inst fn set_isTracked(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_pointer(value: __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>);
            inst fn set_pointerPosition(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>);
            inst fn set_pointerRotation(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>);
            inst fn set_select(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>);
            inst fn set_selectPressed(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_squeeze(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>);
            inst fn set_squeezePressed(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_trackingState(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>);
        }
    }
}

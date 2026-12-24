use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+Features+Interactions+PalmPoseInteraction")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features.Interactions", "PalmPoseInteraction", feature = "UnityEngine+XR+OpenXR+Features+Interactions+PalmPoseInteraction")]
    class PalmPoseInteraction: crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature, marker = UnityObject {
        consts {
            extensionString: &'static str = "XR_EXT_palm_pose";
            featureId: &'static str = "com.unity.openxr.feature.input.palmpose";
            gripSurfacePose: &'static str = "/input/grip_surface/pose";
            kDeviceLocalizedName: &'static str = "Palm Pose Interaction OpenXR";
            palmPose: &'static str = "/input/palm_ext/pose";
            profile: &'static str = "/interaction_profiles/ext/palmpose";
        }
        types {
            #[cfg(feature = "UnityEngine+XR+OpenXR+Features+Interactions+PalmPoseInteraction+PalmPose")]
            pub PalmPose = crate::UnityEngine::XR::OpenXR::Features::Interactions::PalmPoseInteraction_PalmPose;
        }
        methods {
            virtual(34) fn AddAdditiveActions(actionMaps: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature_ActionMapConfig>>>, additiveMap: __il::Gc<crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature_ActionMapConfig>);
            inst fn AddBindingBasedOnRuntimeAPIVersion() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature_ActionBinding>>>;
            virtual(33) fn GetDeviceLayoutName() -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            virtual(9) fn OnInstanceCreate(instance: u64) -> bool;
            virtual(31) fn RegisterActionMapsWithRuntime();
            virtual(29) fn RegisterDeviceLayout();
            virtual(30) fn UnregisterDeviceLayout();
            inst fn _ctor() = ".ctor";
            virtual(28) fn get_IsAdditive() -> bool;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+Features+Interactions+PalmPoseInteraction+PalmPose"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features.Interactions", "PalmPoseInteraction/PalmPose", feature = "UnityEngine+XR+OpenXR+Features+Interactions+PalmPoseInteraction+PalmPose")]
    class PalmPoseInteraction_PalmPose: crate::UnityEngine::InputSystem::XR::XRController {
        fields {
            pub _palmPose_k__BackingField: __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>,
            pub _isTracked_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _trackingState_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>,
            pub _devicePosition_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>,
            pub _deviceRotation_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>,
            pub _palmPosition_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>,
            pub _palmRotation_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>,
        }
        methods {
            virtual(13) fn FinishSetup();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_devicePosition() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>;
            inst fn get_deviceRotation() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>;
            inst fn get_isTracked() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_palmPose() -> __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>;
            inst fn get_palmPosition() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>;
            inst fn get_palmRotation() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>;
            inst fn get_trackingState() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>;
            inst fn set_devicePosition(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>);
            inst fn set_deviceRotation(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>);
            inst fn set_isTracked(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_palmPose(value: __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>);
            inst fn set_palmPosition(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>);
            inst fn set_palmRotation(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::QuaternionControl>);
            inst fn set_trackingState(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>);
        }
    }
}

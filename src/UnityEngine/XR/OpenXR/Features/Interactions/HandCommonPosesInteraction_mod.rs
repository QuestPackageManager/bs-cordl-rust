use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+Features+Interactions+HandCommonPosesInteraction"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features.Interactions", "HandCommonPosesInteraction", feature = "UnityEngine+XR+OpenXR+Features+Interactions+HandCommonPosesInteraction")]
    class HandCommonPosesInteraction: crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature, marker = UnityObject {
        consts {
            aim: &'static str = "/input/aim/pose";
            extensionString: &'static str = "XR_EXT_hand_interaction";
            featureId: &'static str = "com.unity.openxr.feature.input.handinteractionposes";
            grip: &'static str = "/input/grip/pose";
            kDeviceLocalizedName: &'static str = "Hand Interaction Poses OpenXR";
            pinch: &'static str = "/input/pinch_ext/pose";
            poke: &'static str = "/input/poke_ext/pose";
            profile: &'static str = "/interaction_profiles/unity/hand_interaction_poses";
        }
        types {
            #[cfg(feature = "UnityEngine+XR+OpenXR+Features+Interactions+HandCommonPosesInteraction+HandInteractionPoses")]
            pub HandInteractionPoses = crate::UnityEngine::XR::OpenXR::Features::Interactions::HandCommonPosesInteraction_HandInteractionPoses;
        }
        methods {
            virtual(34) fn AddAdditiveActions(actionMaps: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature_ActionMapConfig>>>, additiveMap: __il::Gc<crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature_ActionMapConfig>);
            virtual(33) fn GetDeviceLayoutName() -> __il::Gc<__il::Il2CppString>;
            virtual(32) fn GetInteractionProfileType() -> crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature_InteractionProfileType;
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
    feature = "cordl_class_UnityEngine+XR+OpenXR+Features+Interactions+HandCommonPosesInteraction+HandInteractionPoses"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features.Interactions", "HandCommonPosesInteraction/HandInteractionPoses", feature = "UnityEngine+XR+OpenXR+Features+Interactions+HandCommonPosesInteraction+HandInteractionPoses")]
    class HandCommonPosesInteraction_HandInteractionPoses: crate::UnityEngine::XR::OpenXR::Input::OpenXRDevice {
        fields {
            pub _devicePose_k__BackingField: __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>,
            pub _pointer_k__BackingField: __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>,
            pub _pokePose_k__BackingField: __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>,
            pub _pinchPose_k__BackingField: __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>,
        }
        methods {
            virtual(13) fn FinishSetup();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_devicePose() -> __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>;
            inst fn get_pinchPose() -> __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>;
            inst fn get_pointer() -> __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>;
            inst fn get_pokePose() -> __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>;
            inst fn set_devicePose(value: __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>);
            inst fn set_pinchPose(value: __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>);
            inst fn set_pointer(value: __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>);
            inst fn set_pokePose(value: __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>);
        }
    }
}

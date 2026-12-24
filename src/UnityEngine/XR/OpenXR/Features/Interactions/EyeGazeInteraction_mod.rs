use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+Features+Interactions+EyeGazeInteraction")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features.Interactions", "EyeGazeInteraction", feature = "UnityEngine+XR+OpenXR+Features+Interactions+EyeGazeInteraction")]
    class EyeGazeInteraction: crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature, marker = UnityObject {
        consts {
            extensionString: &'static str = "XR_EXT_eye_gaze_interaction";
            featureId: &'static str = "com.unity.openxr.feature.input.eyetracking";
            kDeviceLocalizedName: &'static str = "Eye Tracking OpenXR";
            layoutName: &'static str = "EyeGaze";
            pose: &'static str = "/input/gaze_ext/pose";
            profile: &'static str = "/interaction_profiles/ext/eye_gaze_interaction";
            userPath: &'static str = "/user/eyes_ext";
        }
        types {
            #[cfg(feature = "UnityEngine+XR+OpenXR+Features+Interactions+EyeGazeInteraction+EyeGazeDevice")]
            pub EyeGazeDevice = crate::UnityEngine::XR::OpenXR::Features::Interactions::EyeGazeInteraction_EyeGazeDevice;
        }
        methods {
            virtual(33) fn GetDeviceLayoutName() -> __il::Gc<__il::Il2CppString>;
            virtual(32) fn GetInteractionProfileType() -> crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature_InteractionProfileType;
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
    feature = "cordl_class_UnityEngine+XR+OpenXR+Features+Interactions+EyeGazeInteraction+EyeGazeDevice"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features.Interactions", "EyeGazeInteraction/EyeGazeDevice", feature = "UnityEngine+XR+OpenXR+Features+Interactions+EyeGazeInteraction+EyeGazeDevice")]
    class EyeGazeInteraction_EyeGazeDevice: crate::UnityEngine::XR::OpenXR::Input::OpenXRDevice {
        fields {
            pub _pose_k__BackingField: __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>,
        }
        methods {
            virtual(13) fn FinishSetup();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_pose() -> __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>;
            inst fn set_pose(value: __il::Gc<crate::UnityEngine::XR::OpenXR::Input::PoseControl>);
        }
    }
}

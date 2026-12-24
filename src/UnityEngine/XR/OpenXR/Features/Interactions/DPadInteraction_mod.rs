use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+Features+Interactions+DPadInteraction")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features.Interactions", "DPadInteraction", feature = "UnityEngine+XR+OpenXR+Features+Interactions+DPadInteraction")]
    class DPadInteraction: crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature, fields_at = 0x6c, marker = UnityObject {
        fields {
            pub forceThresholdLeft: f32,
            pub forceThresholdReleaseLeft: f32,
            pub centerRegionLeft: f32,
            pub wedgeAngleLeft: f32,
            pub isStickyLeft: bool,
            pub forceThresholdRight: f32,
            pub forceThresholdReleaseRight: f32,
            pub centerRegionRight: f32,
            pub wedgeAngleRight: f32,
            pub isStickyRight: bool,
            pub extensionStrings: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
        consts {
            featureId: &'static str = "com.unity.openxr.feature.input.dpadinteraction";
            kDeviceLocalizedName: &'static str = "DPad Interaction OpenXR";
            layoutName: &'static str = "XRDPad";
            profile: &'static str = "/interaction_profiles/unity/dpad";
            thumbstickDpadDown: &'static str = "/input/thumbstick/dpad_down";
            thumbstickDpadLeft: &'static str = "/input/thumbstick/dpad_left";
            thumbstickDpadRight: &'static str = "/input/thumbstick/dpad_right";
            thumbstickDpadUp: &'static str = "/input/thumbstick/dpad_up";
            trackpadDpadCenter: &'static str = "/input/trackpad/dpad_center";
            trackpadDpadDown: &'static str = "/input/trackpad/dpad_down";
            trackpadDpadLeft: &'static str = "/input/trackpad/dpad_left";
            trackpadDpadRight: &'static str = "/input/trackpad/dpad_right";
            trackpadDpadUp: &'static str = "/input/trackpad/dpad_up";
        }
        types {
            #[cfg(feature = "UnityEngine+XR+OpenXR+Features+Interactions+DPadInteraction+DPad")]
            pub DPad = crate::UnityEngine::XR::OpenXR::Features::Interactions::DPadInteraction_DPad;
        }
        methods {
            virtual(34) fn AddAdditiveActions(actionMaps: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature_ActionMapConfig>>>, additiveMap: __il::Gc<crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature_ActionMapConfig>);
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
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+Features+Interactions+DPadInteraction+DPad")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features.Interactions", "DPadInteraction/DPad", feature = "UnityEngine+XR+OpenXR+Features+Interactions+DPadInteraction+DPad")]
    class DPadInteraction_DPad: crate::UnityEngine::InputSystem::XR::XRController {
        fields {
            pub _thumbstickDpadUp_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _thumbstickDpadDown_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _thumbstickDpadLeft_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _thumbstickDpadRight_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _trackpadDpadUp_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _trackpadDpadDown_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _trackpadDpadLeft_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _trackpadDpadRight_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _trackpadDpadCenter_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
        }
        methods {
            virtual(13) fn FinishSetup();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_thumbstickDpadDown() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_thumbstickDpadLeft() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_thumbstickDpadRight() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_thumbstickDpadUp() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_trackpadDpadCenter() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_trackpadDpadDown() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_trackpadDpadLeft() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_trackpadDpadRight() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_trackpadDpadUp() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn set_thumbstickDpadDown(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_thumbstickDpadLeft(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_thumbstickDpadRight(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_thumbstickDpadUp(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_trackpadDpadCenter(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_trackpadDpadDown(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_trackpadDpadLeft(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_trackpadDpadRight(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_trackpadDpadUp(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
        }
    }
}

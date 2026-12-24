use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+Features+Interactions+AndroidMouseInteractionProfile"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features.Interactions", "AndroidMouseInteractionProfile", feature = "UnityEngine+XR+OpenXR+Features+Interactions+AndroidMouseInteractionProfile")]
    class AndroidMouseInteractionProfile: crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature, marker = UnityObject {
        consts {
            aimPath: &'static str = "/input/aim/pose";
            clickPath: &'static str = "/input/select/click";
            extensionString: &'static str = "XR_ANDROID_mouse_interaction";
            featureId: &'static str = "com.unity.openxr.feature.input.androidmouse";
            k_DeviceLocalizedName: &'static str = "Android Mouse Interaction";
            profile: &'static str = "/interaction_profiles/android/mouse_interaction_android";
            scrollPath: &'static str = "/input/scroll_android/value";
            secondaryClickPath: &'static str = "/input/secondary_android/click";
            tertiaryClickPath: &'static str = "/input/tertiary_android/click";
        }
        types {
            #[cfg(feature = "UnityEngine+XR+OpenXR+Features+Interactions+AndroidMouseInteractionProfile+AndroidMouseInteraction")]
            pub AndroidMouseInteraction = crate::UnityEngine::XR::OpenXR::Features::Interactions::AndroidMouseInteractionProfile_AndroidMouseInteraction;
            #[cfg(feature = "UnityEngine+XR+OpenXR+Features+Interactions+AndroidMouseInteractionProfile+AndroidMouseInteractionState")]
            pub AndroidMouseInteractionState = crate::UnityEngine::XR::OpenXR::Features::Interactions::AndroidMouseInteractionProfile_AndroidMouseInteractionState;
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
    feature = "cordl_class_UnityEngine+XR+OpenXR+Features+Interactions+AndroidMouseInteractionProfile+AndroidMouseInteraction"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features.Interactions", "AndroidMouseInteractionProfile/AndroidMouseInteraction", feature = "UnityEngine+XR+OpenXR+Features+Interactions+AndroidMouseInteractionProfile+AndroidMouseInteraction")]
    class AndroidMouseInteractionProfile_AndroidMouseInteraction: crate::UnityEngine::InputSystem::InputDevice {
        fields {
            pub _click_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _secondaryClick_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _tertiaryClick_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _scroll_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector2Control>,
        }
        methods {
            virtual(13) fn FinishSetup();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_click() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_scroll() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector2Control>;
            inst fn get_secondaryClick() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_tertiaryClick() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn set_click(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_scroll(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector2Control>);
            inst fn set_secondaryClick(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_tertiaryClick(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+Features+Interactions+AndroidMouseInteractionProfile+AndroidMouseInteractionState"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features.Interactions", "AndroidMouseInteractionProfile/AndroidMouseInteractionState", feature = "UnityEngine+XR+OpenXR+Features+Interactions+AndroidMouseInteractionProfile+AndroidMouseInteractionState")]
    struct AndroidMouseInteractionProfile_AndroidMouseInteractionState, default = zeroed {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputStateTypeInfo,
        }
        fields {
            pub click: bool,
            pub secondaryClick: bool,
            pub tertiaryClick: bool,
            pub scroll: crate::UnityEngine::Vector2,
            __cordl_padding: crate::__cordl::Padding<60, u8>,
        }
        consts {
            k_SizeInBytes: i32 = 71i32;
        }
        methods {
            inst fn get_format() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}

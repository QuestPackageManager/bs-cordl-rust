use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRKeyboard")]
cordl_type! {
    #[il2cpp("", "OVRKeyboard", feature = "OVRKeyboard")]
    class OVRKeyboard: __il::Il2CppObject {
        types {
            #[cfg(feature = "OVRKeyboard+TrackedKeyboardInfo")]
            pub TrackedKeyboardInfo = crate::GlobalNamespace::OVRKeyboard_TrackedKeyboardInfo;
            #[cfg(feature = "OVRKeyboard+TrackedKeyboardState")]
            pub TrackedKeyboardState = crate::GlobalNamespace::OVRKeyboard_TrackedKeyboardState;
        }
        methods {
            static fn GetKeyboardState() -> crate::GlobalNamespace::OVRKeyboard_TrackedKeyboardState;
            static fn GetSystemKeyboardInfo(keyboardQueryFlags: crate::GlobalNamespace::OVRPlugin_TrackedKeyboardQueryFlags, keyboardInfo: __il::ByRefMut<crate::GlobalNamespace::OVRKeyboard_TrackedKeyboardInfo>) -> bool;
            static fn StopKeyboardTracking(keyboardInfo: crate::GlobalNamespace::OVRKeyboard_TrackedKeyboardInfo) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_OVRKeyboard+TrackedKeyboardInfo")]
cordl_type! {
    #[il2cpp("", "OVRKeyboard/TrackedKeyboardInfo", feature = "OVRKeyboard+TrackedKeyboardInfo")]
    struct OVRKeyboard_TrackedKeyboardInfo {
        fields {
            pub Name: __il::Gc<__il::Il2CppString>,
            pub Identifier: u64,
            pub Dimensions: crate::UnityEngine::Vector3,
            pub KeyboardFlags: crate::GlobalNamespace::OVRPlugin_TrackedKeyboardFlags,
            pub SupportedPresentationStyles: crate::GlobalNamespace::OVRPlugin_TrackedKeyboardPresentationStyles,
        }
    }
}
#[cfg(feature = "cordl_class_OVRKeyboard+TrackedKeyboardState")]
cordl_type! {
    #[il2cpp("", "OVRKeyboard/TrackedKeyboardState", feature = "OVRKeyboard+TrackedKeyboardState")]
    struct OVRKeyboard_TrackedKeyboardState {
        fields {
            pub isPositionValid: bool,
            pub isPositionTracked: bool,
            pub isOrientationValid: bool,
            pub isOrientationTracked: bool,
            pub position: crate::UnityEngine::Vector3,
            pub rotation: crate::UnityEngine::Quaternion,
            pub timeInSeconds: f64,
        }
    }
}

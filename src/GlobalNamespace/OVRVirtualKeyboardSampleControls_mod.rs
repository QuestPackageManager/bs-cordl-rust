use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRVirtualKeyboardSampleControls")]
cordl_type! {
    #[il2cpp("", "OVRVirtualKeyboardSampleControls", feature = "OVRVirtualKeyboardSampleControls")]
    class OVRVirtualKeyboardSampleControls: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub ShowButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub MoveButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub HideButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub MoveNearButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub MoveFarButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub DestroyKeyboardButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub keyboard: __il::Gc<crate::GlobalNamespace::OVRVirtualKeyboard>,
            pub keyboardPrefab: __il::Gc<crate::GlobalNamespace::OVRVirtualKeyboard>,
            pub inputHandler: __il::Gc<crate::GlobalNamespace::OVRVirtualKeyboardSampleInputHandler>,
            pub isMovingKeyboard_: bool,
            pub isMovingKeyboardFinished_: bool,
            pub keyboardMoveDistance_: f32,
            pub keyboardScale_: f32,
            pub keyboardBackup: crate::GlobalNamespace::OVRVirtualKeyboardSampleControls_OVRVirtualKeyboardBackup,
        }
        consts {
            THUMBSTICK_DEADZONE: f32 = 0.2f32;
        }
        types {
            #[cfg(feature = "OVRVirtualKeyboardSampleControls+OVRVirtualKeyboardBackup")]
            pub OVRVirtualKeyboardBackup = crate::GlobalNamespace::OVRVirtualKeyboardSampleControls_OVRVirtualKeyboardBackup;
        }
        methods {
            inst fn CreateKeyboard() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn DestroyKeyboard();
            inst fn HideKeyboard();
            inst fn MoveKeyboard();
            inst fn MoveKeyboardFar();
            inst fn MoveKeyboardNear();
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnHideKeyboard();
            inst fn ShowKeyboard();
            inst fn Start();
            inst fn Update();
            inst fn UpdateButtonInteractable();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRVirtualKeyboardSampleControls+OVRVirtualKeyboardBackup")]
cordl_type! {
    #[il2cpp("", "OVRVirtualKeyboardSampleControls/OVRVirtualKeyboardBackup", feature = "OVRVirtualKeyboardSampleControls+OVRVirtualKeyboardBackup")]
    struct OVRVirtualKeyboardSampleControls_OVRVirtualKeyboardBackup {
        fields {
            pub _position: crate::UnityEngine::Vector3,
            pub _rotation: crate::UnityEngine::Quaternion,
            pub _scale: crate::UnityEngine::Vector3,
            pub _rightControllerDirectTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _rightControllerRootTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _leftControllerDirectTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _leftControllerRootTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _controllerRayInteraction: bool,
            pub _controllerDirectInteraction: bool,
            pub _handLeft: __il::Gc<crate::GlobalNamespace::OVRHand>,
            pub _handRight: __il::Gc<crate::GlobalNamespace::OVRHand>,
            pub _handRayInteraction: bool,
            pub _handDirectInteraction: bool,
            pub _controllerRaycaster: __il::Gc<crate::UnityEngine::EventSystems::OVRPhysicsRaycaster>,
            pub _handRaycaster: __il::Gc<crate::UnityEngine::EventSystems::OVRPhysicsRaycaster>,
            pub _textHandlerField: __il::Gc<crate::UnityEngine::UI::InputField>,
        }
        methods {
            inst fn RestoreTo(keyboard: __il::Gc<crate::GlobalNamespace::OVRVirtualKeyboard>);
            inst fn _ctor(keyboard: __il::Gc<crate::GlobalNamespace::OVRVirtualKeyboard>) = ".ctor";
        }
    }
}

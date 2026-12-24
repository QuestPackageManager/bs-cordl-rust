use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_VRUIControls+VRPointer")]
cordl_type! {
    #[il2cpp("VRUIControls", "VRPointer", feature = "VRUIControls+VRPointer")]
    class VRPointer: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _leftVRController: __il::Gc<crate::GlobalNamespace::VRController>,
            pub _rightVRController: __il::Gc<crate::GlobalNamespace::VRController>,
            pub _laserPointerPrefab: __il::Gc<crate::VRUIControls::VRLaserPointer>,
            pub _cursorPrefab: __il::Gc<crate::UnityEngine::Transform>,
            pub _defaultLaserPointerLength: f32,
            pub _laserPointerWidth: f32,
            pub lastUsedControllerChangedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::VRController>>>,
            pub _currentPointerData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>,
            pub _laserPointer: __il::Gc<crate::VRUIControls::VRLaserPointer>,
            pub _cursorTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _leftLaserPointer: __il::Gc<crate::VRUIControls::VRLaserPointer>,
            pub _rightLaserPointer: __il::Gc<crate::VRUIControls::VRLaserPointer>,
            pub _leftCursorTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _rightCursorTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _eventSystem: __il::Gc<crate::UnityEngine::EventSystems::EventSystem>,
            pub _lastSelectedVrController: __il::Gc<crate::GlobalNamespace::VRController>,
            pub _lastSelectedControllerWasRight: bool,
            pub _rightControllerWasReleased: bool,
            pub _leftControllerWasReleased: bool,
            pub _hasLaserPointers: bool,
            pub _hasCursors: bool,
        }
        consts {
            kScrollMultiplier: f32 = 1f32;
            kTriggerThreshold: f32 = 0.1f32;
        }
        methods {
            inst fn Awake();
            inst fn CreateCursors() -> bool;
            inst fn CreateLaserPointers() -> bool;
            inst fn HideCursors();
            inst fn HideLaserPointers();
            inst fn HideLaserPointersAndCursors();
            inst fn IsLeftControllerDown() -> bool;
            inst fn IsRightControllerDown() -> bool;
            inst fn LateUpdate();
            ctor fn New();
            inst fn OnApplicationFocus(hasFocus: bool);
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn Process(pointerEventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn RefreshLaserPointerAndLaserHit(pointerData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn SelectLeftController();
            inst fn SelectRightController();
            inst fn SetupLaserPointer(laserPointer: __il::Gc<crate::VRUIControls::VRLaserPointer>);
            inst fn ShowLastSelectedPointer();
            inst fn _ctor() = ".ctor";
            inst fn add_lastUsedControllerChangedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::VRController>>>);
            inst fn get_cursorPosition() -> crate::UnityEngine::Vector3;
            inst fn get_cursorTransform() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_flatCanvasWorldPosition() -> crate::UnityEngine::Vector2;
            inst fn get_lastSelectedVrController() -> __il::Gc<crate::GlobalNamespace::VRController>;
            inst fn get_pointingOver() -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn get_state() -> __il::Gc<__il::Il2CppString>;
            inst fn remove_lastUsedControllerChangedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::VRController>>>);
        }
    }
}

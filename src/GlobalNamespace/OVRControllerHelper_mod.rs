use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRControllerHelper")]
cordl_type! {
    #[il2cpp("", "OVRControllerHelper", feature = "OVRControllerHelper")]
    class OVRControllerHelper: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::UnityEngine::EventSystems::OVRInputModule_InputSource,
        }
        fields {
            pub m_modelOculusTouchQuestAndRiftSLeftController: __il::Gc<crate::UnityEngine::GameObject>,
            pub m_modelOculusTouchQuestAndRiftSRightController: __il::Gc<crate::UnityEngine::GameObject>,
            pub m_modelOculusTouchRiftLeftController: __il::Gc<crate::UnityEngine::GameObject>,
            pub m_modelOculusTouchRiftRightController: __il::Gc<crate::UnityEngine::GameObject>,
            pub m_modelOculusTouchQuest2LeftController: __il::Gc<crate::UnityEngine::GameObject>,
            pub m_modelOculusTouchQuest2RightController: __il::Gc<crate::UnityEngine::GameObject>,
            pub m_modelMetaTouchProLeftController: __il::Gc<crate::UnityEngine::GameObject>,
            pub m_modelMetaTouchProRightController: __il::Gc<crate::UnityEngine::GameObject>,
            pub m_modelMetaTouchPlusLeftController: __il::Gc<crate::UnityEngine::GameObject>,
            pub m_modelMetaTouchPlusRightController: __il::Gc<crate::UnityEngine::GameObject>,
            pub m_controller: crate::GlobalNamespace::OVRInput_Controller,
            pub m_showState: crate::GlobalNamespace::OVRInput_InputDeviceShowState,
            pub showWhenHandsArePoweredByNaturalControllerPoses: bool,
            pub m_animator: __il::Gc<crate::UnityEngine::Animator>,
            pub RayHelper: __il::Gc<crate::GlobalNamespace::OVRRayHelper>,
            pub m_activeController: __il::Gc<crate::UnityEngine::GameObject>,
            pub m_controllerModelsInitialized: bool,
            pub m_hasInputFocus: bool,
            pub m_hasInputFocusPrev: bool,
            pub m_isActive: bool,
            pub activeControllerType: crate::GlobalNamespace::OVRControllerHelper_ControllerType,
            pub m_prevControllerConnected: bool,
            pub m_prevControllerConnectedCached: bool,
            pub m_prevControllerInHandState: crate::GlobalNamespace::OVRInput_ControllerInHandState,
        }
        types {
            #[cfg(feature = "OVRControllerHelper+ControllerType")]
            pub ControllerType = crate::GlobalNamespace::OVRControllerHelper_ControllerType;
        }
        methods {
            inst fn GetHand() -> crate::GlobalNamespace::OVRPlugin_Hand;
            inst fn GetPointerRayTransform() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn InitializeControllerModels();
            inst fn InputFocusAquired();
            inst fn InputFocusLost();
            inst fn IsActive() -> bool;
            inst fn IsPressed() -> bool;
            inst fn IsReleased() -> bool;
            inst fn IsValid() -> bool;
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn OnSceneChanged(unloading: crate::UnityEngine::SceneManagement::Scene, loading: crate::UnityEngine::SceneManagement::Scene);
            inst fn Start();
            inst fn Update();
            inst fn UpdatePointerRay(rayData: crate::GlobalNamespace::OVRInputRayData);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRControllerHelper+ControllerType")]
cordl_type! {
    #[il2cpp("", "OVRControllerHelper/ControllerType")]
    enum OVRControllerHelper_ControllerType: i32 {
        Quest2 = 3i32,
        QuestAndRiftS = 1i32,
        Rift = 2i32,
        TouchPlus = 5i32,
        TouchPro = 4i32,
    }
}

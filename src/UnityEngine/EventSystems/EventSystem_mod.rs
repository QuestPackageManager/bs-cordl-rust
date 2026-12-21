use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+EventSystem")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "EventSystem", feature = "UnityEngine+EventSystems+EventSystem")]
    class EventSystem: crate::UnityEngine::EventSystems::UIBehaviour {
        fields {
            pub m_SystemInputModules: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::EventSystems::BaseInputModule>>>,
            pub m_CurrentInputModule: __il::Gc<crate::UnityEngine::EventSystems::BaseInputModule>,
            pub m_FirstSelected: __il::Gc<crate::UnityEngine::GameObject>,
            pub m_sendNavigationEvents: bool,
            pub m_DragThreshold: i32,
            pub m_CurrentSelected: __il::Gc<crate::UnityEngine::GameObject>,
            pub m_HasFocus: bool,
            pub m_SelectionGuard: bool,
            pub m_DummyData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>,
            pub m_Started: bool,
            pub m_IsTrackingUIToolkitPanels: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+EventSystems+EventSystem+UIToolkitOverrideConfig")]
            pub UIToolkitOverrideConfig = crate::UnityEngine::EventSystems::EventSystem_UIToolkitOverrideConfig;
        }
        methods {
            inst fn ChangeEventModule(_cordl_module: __il::Gc<crate::UnityEngine::EventSystems::BaseInputModule>);
            inst fn CreateUIToolkitPanelGameObject(panel: __il::Gc<crate::UnityEngine::UIElements::BaseRuntimePanel>);
            inst fn IsPointerOverGameObject_0() -> bool = "IsPointerOverGameObject";
            inst fn IsPointerOverGameObject_i32_1(pointerId: i32) -> bool = "IsPointerOverGameObject";
            ctor fn New();
            virtual(17) fn OnApplicationFocus(hasFocus: bool);
            virtual(7) fn OnDisable();
            virtual(5) fn OnEnable();
            inst fn RaycastAll(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>, raycastResults: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::EventSystems::RaycastResult>>);
            static fn RaycastComparer(lhs: crate::UnityEngine::EventSystems::RaycastResult, rhs: crate::UnityEngine::EventSystems::RaycastResult) -> i32;
            inst fn SetSelectedGameObject_BaseEventData0(selected: __il::Gc<crate::UnityEngine::GameObject>, pointer: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>) = "SetSelectedGameObject";
            inst fn SetSelectedGameObject_GameObject1(selected: __il::Gc<crate::UnityEngine::GameObject>) = "SetSelectedGameObject";
            static fn SetUITookitEventSystemOverride(activeEventSystem: __il::Gc<crate::UnityEngine::EventSystems::EventSystem>, sendEvents: bool, createPanelGameObjectsOnStart: bool);
            virtual(6) fn Start();
            inst fn StartTrackingUIToolkitPanels();
            inst fn StopTrackingUIToolkitPanels();
            inst fn TickModules();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            virtual(18) fn Update();
            inst fn UpdateModules();
            inst fn _ctor() = ".ctor";
            inst fn get_alreadySelecting() -> bool;
            inst fn get_baseEventDataCache() -> __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>;
            inst fn get_createUIToolkitPanelGameObjectsOnStart() -> bool;
            static fn get_current() -> __il::Gc<crate::UnityEngine::EventSystems::EventSystem>;
            inst fn get_currentInputModule() -> __il::Gc<crate::UnityEngine::EventSystems::BaseInputModule>;
            inst fn get_currentSelectedGameObject() -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn get_firstSelectedGameObject() -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn get_isFocused() -> bool;
            inst fn get_isUIToolkitActiveEventSystem() -> bool;
            inst fn get_lastSelectedGameObject() -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn get_pixelDragThreshold() -> i32;
            inst fn get_sendNavigationEvents() -> bool;
            inst fn get_sendUIToolkitEvents() -> bool;
            static fn set_current(value: __il::Gc<crate::UnityEngine::EventSystems::EventSystem>);
            inst fn set_firstSelectedGameObject(value: __il::Gc<crate::UnityEngine::GameObject>);
            inst fn set_pixelDragThreshold(value: i32);
            inst fn set_sendNavigationEvents(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+EventSystem+UIToolkitOverrideConfig")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "EventSystem/UIToolkitOverrideConfig", feature = "UnityEngine+EventSystems+EventSystem+UIToolkitOverrideConfig")]
    struct EventSystem_UIToolkitOverrideConfig {
        fields {
            pub activeEventSystem: __il::Gc<crate::UnityEngine::EventSystems::EventSystem>,
            pub sendEvents: bool,
            pub createPanelGameObjectsOnStart: bool,
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIToolkitInteroperabilityBridge")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UIToolkitInteroperabilityBridge", feature = "UnityEngine+UIElements+UIToolkitInteroperabilityBridge")]
    class UIToolkitInteroperabilityBridge: __il::Il2CppObject {
        fields {
            pub m_EventSystem: __il::Gc<crate::UnityEngine::EventSystems::EventSystem>,
            pub m_OverrideUIToolkitEvents: bool,
            pub m_HandlerTypes: crate::UnityEngine::UIElements::UIToolkitInteroperabilityBridge_EventHandlerTypes,
            pub m_WorldPickingLayers: crate::UnityEngine::LayerMask,
            pub m_WorldPickingMaxDistance: f32,
            pub m_CreateDefaultPanelComponents: bool,
            pub m_Started: bool,
            pub m_Enabled: bool,
            pub m_IsTrackingPanels: bool,
            pub m_WorldSpaceGo: __il::Gc<crate::UnityEngine::GameObject>,
            pub trackedPanels: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::BaseRuntimePanel>>>,
            pub destroyedActions: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::UIElements::BaseRuntimePanel>, __il::Gc<crate::System::Action>>>,
            pub m_InputSettings: crate::UnityEngine::UIElements::PanelInputConfiguration_Settings,
            pub m_OldOverrideUIToolkitEvents: bool,
            pub m_OldHandlerTypes: crate::UnityEngine::UIElements::UIToolkitInteroperabilityBridge_EventHandlerTypes,
            pub m_OldCreateDefaultPanelComponents: bool,
            pub m_OldDefaultEventCameraIsMainCamera: bool,
            pub m_OldEventCamerasHash: i64,
            pub m_PanelsToRemove: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::BaseRuntimePanel>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+UIToolkitInteroperabilityBridge+EventHandlerTypes")]
            pub EventHandlerTypes = crate::UnityEngine::UIElements::UIToolkitInteroperabilityBridge_EventHandlerTypes;
        }
        methods {
            inst fn Apply(input: __il::Gc<crate::UnityEngine::UIElements::PanelInputConfiguration>);
            inst fn ApplyCameraProperties();
            inst fn ApplyOtherProperties();
            inst fn ApplyOverrideUIToolkitEvents();
            inst fn CreatePanelGameObject(panel: __il::Gc<crate::UnityEngine::UIElements::BaseRuntimePanel>);
            inst fn CreateWorldSpacePanelGameObject();
            inst fn DestroyPanelGameObject(panel: __il::Gc<crate::UnityEngine::UIElements::BaseRuntimePanel>);
            inst fn DestroyWorldSpacePanelGameObject();
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn Start();
            inst fn StartTrackingPanel(panel: __il::Gc<crate::UnityEngine::UIElements::BaseRuntimePanel>);
            inst fn StartTrackingUIToolkitPanels();
            inst fn StopTrackingUIToolkitPanels();
            inst fn Update();
            inst fn UpdatePanelGameObject(panel: __il::Gc<crate::UnityEngine::UIElements::BaseRuntimePanel>);
            inst fn UpdatePanelGameObjects();
            inst fn UpdatePanelTracking();
            inst fn _ctor() = ".ctor";
            inst fn get_createDefaultPanelComponents() -> bool;
            inst fn get_eventSystem() -> __il::Gc<crate::UnityEngine::EventSystems::EventSystem>;
            inst fn get_handlerTypes() -> crate::UnityEngine::UIElements::UIToolkitInteroperabilityBridge_EventHandlerTypes;
            inst fn get_overrideUIToolkitEvents() -> bool;
            inst fn get_shouldTrackPanels() -> bool;
            inst fn get_worldPickingLayers() -> i32;
            inst fn get_worldPickingMaxDistance() -> f32;
            inst fn set_createDefaultPanelComponents(value: bool);
            inst fn set_eventSystem(value: __il::Gc<crate::UnityEngine::EventSystems::EventSystem>);
            inst fn set_handlerTypes(value: crate::UnityEngine::UIElements::UIToolkitInteroperabilityBridge_EventHandlerTypes);
            inst fn set_overrideUIToolkitEvents(value: bool);
            inst fn set_worldPickingLayers(value: i32);
            inst fn set_worldPickingMaxDistance(value: f32);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+UIToolkitInteroperabilityBridge+EventHandlerTypes"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UIToolkitInteroperabilityBridge/EventHandlerTypes")]
    enum UIToolkitInteroperabilityBridge_EventHandlerTypes: i32 {
        ScreenOverlay = 1i32,
        WorldSpace = 2i32,
    }
}

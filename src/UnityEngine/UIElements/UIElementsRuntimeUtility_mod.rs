use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIElementsRuntimeUtility")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UIElementsRuntimeUtility", feature = "UnityEngine+UIElements+UIElementsRuntimeUtility")]
    class UIElementsRuntimeUtility: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+UIElements+UIElementsRuntimeUtility+CreateRuntimePanelDelegate")]
            pub CreateRuntimePanelDelegate = crate::UnityEngine::UIElements::UIElementsRuntimeUtility_CreateRuntimePanelDelegate;
        }
        methods {
            static fn BeginRenderOverlays(displayIndex: i32);
            static fn CreateEvent(systemEvent: __il::Gc<crate::UnityEngine::Event>) -> __il::Gc<crate::UnityEngine::UIElements::EventBase>;
            static fn DisableRenderingAndInputCallbacks();
            static fn DisposeRuntimePanel(ownerObject: __il::Gc<crate::UnityEngine::ScriptableObject>);
            static fn EnableRenderingAndInputCallbacks();
            static fn EndRenderOverlays(displayIndex: i32);
            static fn FindOrCreateRuntimePanel(ownerObject: __il::Gc<crate::UnityEngine::ScriptableObject>, createDelegate: __il::Gc<crate::UnityEngine::UIElements::UIElementsRuntimeUtility_CreateRuntimePanelDelegate>) -> __il::Gc<crate::UnityEngine::UIElements::BaseRuntimePanel>;
            static fn FlipDeltaY(delta: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2;
            static fn FlipY(p: crate::UnityEngine::Vector2, displayHeight: f32) -> crate::UnityEngine::Vector2;
            static fn GetPlayerPanelsByRenderMode(outScreenSpaceOverlayPanels: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::BaseRuntimePanel>>>, outWorldSpacePanels: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::BaseRuntimePanel>>>);
            static fn GetRuntimeDisplayHeight(targetDisplay: i32) -> f32;
            static fn GetSortedPlayerPanels() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::BaseRuntimePanel>>>;
            static fn GetSortedScreenOverlayPlayerPanels() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::BaseRuntimePanel>>>;
            static fn GetWorldSpacePlayerPanels() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::BaseRuntimePanel>>>;
            static fn MarkPotentiallyEmpty(settings: __il::Gc<crate::UnityEngine::UIElements::PanelSettings>);
            static fn MultiDisplayBottomLeftToPanelPosition(position: crate::UnityEngine::Vector2, targetDisplay: __il::ByRefMut<crate::System::Nullable_1<i32>>) -> crate::UnityEngine::Vector2;
            static fn MultiDisplayToLocalScreenPosition(position: crate::UnityEngine::Vector2, targetDisplay: __il::ByRefMut<crate::System::Nullable_1<i32>>) -> crate::UnityEngine::Vector2;
            static fn PanelToScreenBottomLeftPosition(panelPosition: crate::UnityEngine::Vector2, targetDisplay: i32) -> crate::UnityEngine::Vector2;
            static fn RegisterCachedPanelInternal(instanceID: i32, panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            static fn RegisterEventSystem(eventSystem: __il::Gc<crate::UnityEngine::Object>);
            static fn RemoveCachedPanelInternal(instanceID: i32);
            static fn RemoveUnusedPanels();
            static fn RenderOffscreenPanels();
            static fn RenderOverlaysBeforePriority(displayIndex: i32, maxPriority: f32);
            static fn RenderPanel(panel: __il::Gc<crate::UnityEngine::UIElements::BaseRuntimePanel>, restoreState: bool);
            static fn RepaintPanel(panel: __il::Gc<crate::UnityEngine::UIElements::BaseRuntimePanel>);
            static fn RepaintPanels(onlyOffscreen: bool);
            static fn ScreenBottomLeftToPanelDelta(delta: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2;
            static fn ScreenBottomLeftToPanelPosition(position: crate::UnityEngine::Vector2, targetDisplay: i32) -> crate::UnityEngine::Vector2;
            static fn SetPanelOrderingDirty();
            static fn SetPanelsDrawInCameraDirty();
            static fn SortPanels();
            static fn UnregisterEventSystem(eventSystem: __il::Gc<crate::UnityEngine::Object>);
            static fn UpdateEventSystem();
            static fn UpdatePanels();
            static fn add_onCreatePanel(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::BaseRuntimePanel>>>);
            static fn get_activeEventSystem() -> __il::Gc<crate::UnityEngine::Object>;
            static fn get_autoUpdateEventSystem() -> bool;
            static fn get_defaultEventSystem() -> __il::Gc<crate::UnityEngine::UIElements::DefaultEventSystem>;
            static fn get_overrideUseDefaultEventSystem() -> crate::System::Nullable_1<bool>;
            static fn get_useDefaultEventSystem() -> bool;
            static fn remove_onCreatePanel(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::BaseRuntimePanel>>>);
            static fn set_activeEventSystem(value: __il::Gc<crate::UnityEngine::Object>);
            static fn set_overrideUseDefaultEventSystem(value: crate::System::Nullable_1<bool>);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+UIElementsRuntimeUtility+CreateRuntimePanelDelegate"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UIElementsRuntimeUtility/CreateRuntimePanelDelegate", feature = "UnityEngine+UIElements+UIElementsRuntimeUtility+CreateRuntimePanelDelegate")]
    class UIElementsRuntimeUtility_CreateRuntimePanelDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(ownerObject: __il::Gc<crate::UnityEngine::ScriptableObject>) -> __il::Gc<crate::UnityEngine::UIElements::BaseRuntimePanel>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}

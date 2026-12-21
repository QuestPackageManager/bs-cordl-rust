use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIElementsUtility")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UIElementsUtility", feature = "UnityEngine+UIElements+UIElementsUtility")]
    class UIElementsUtility: __il::Il2CppObject {
        implements {
            crate::UnityEngine::UIElements::IUIElementsUtility,
        }
        methods {
            static fn BeginContainerGUI(cache: __il::Gc<crate::UnityEngine::GUILayoutUtility_LayoutCache>, evt: __il::Gc<crate::UnityEngine::Event>, container: __il::Gc<crate::UnityEngine::UIElements::IMGUIContainer>);
            static fn CreateEvent_Event0(systemEvent: __il::Gc<crate::UnityEngine::Event>) -> __il::Gc<crate::UnityEngine::UIElements::EventBase> = "CreateEvent";
            static fn CreateEvent_EventType1(systemEvent: __il::Gc<crate::UnityEngine::Event>, eventType: crate::UnityEngine::EventType) -> __il::Gc<crate::UnityEngine::UIElements::EventBase> = "CreateEvent";
            static fn DoDispatch(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>) -> bool;
            static fn EndContainerGUI(evt: __il::Gc<crate::UnityEngine::Event>, layoutSize: crate::UnityEngine::Rect);
            static fn GetAllPanels(panels: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::Panel>>>, contextType: crate::UnityEngine::UIElements::ContextType);
            static fn GetPanelsIterator() -> crate::System::Collections::Generic::Dictionary_2_Enumerator<i32, __il::Gc<crate::UnityEngine::UIElements::Panel>>;
            static fn MarkStyleSheetAsChanged(styleSheet: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>);
            ctor fn New();
            static fn ParseMenuName(menuName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn PixelsPerUnitScaleForElement(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, sprite: __il::Gc<crate::UnityEngine::Sprite>) -> f32;
            static fn RebuildDirtyStyleSheets();
            static fn RegisterCachedPanel(instanceID: i32, panel: __il::Gc<crate::UnityEngine::UIElements::Panel>);
            static fn RemoveCachedPanel(instanceID: i32);
            static fn TryGetPanel(instanceID: i32, panel: __il::ByRefMut<__il::Gc<crate::UnityEngine::UIElements::Panel>>) -> bool;
            inst fn UnityEngine_UIElements_IUIElementsUtility_CleanupRoots() -> bool = "UnityEngine.UIElements.IUIElementsUtility.CleanupRoots";
            inst fn UnityEngine_UIElements_IUIElementsUtility_EndContainerGUIFromException(exception: __il::Gc<crate::System::Exception>) -> bool = "UnityEngine.UIElements.IUIElementsUtility.EndContainerGUIFromException";
            inst fn UnityEngine_UIElements_IUIElementsUtility_MakeCurrentIMGUIContainerDirty() -> bool = "UnityEngine.UIElements.IUIElementsUtility.MakeCurrentIMGUIContainerDirty";
            inst fn UnityEngine_UIElements_IUIElementsUtility_ProcessEvent(instanceID: i32, nativeEventPtr: crate::System::IntPtr, eventHandled: __il::ByRefMut<bool>) -> bool = "UnityEngine.UIElements.IUIElementsUtility.ProcessEvent";
            inst fn UnityEngine_UIElements_IUIElementsUtility_ReleaseCapture() -> bool = "UnityEngine.UIElements.IUIElementsUtility.ReleaseCapture";
            inst fn UnityEngine_UIElements_IUIElementsUtility_TakeCapture() -> bool = "UnityEngine.UIElements.IUIElementsUtility.TakeCapture";
            inst fn _ctor() = ".ctor";
            static fn get_isOSXContextualMenuPlatform() -> bool;
        }
    }
}

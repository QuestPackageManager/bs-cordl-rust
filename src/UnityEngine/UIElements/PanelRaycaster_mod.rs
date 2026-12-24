use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PanelRaycaster")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PanelRaycaster", feature = "UnityEngine+UIElements+PanelRaycaster")]
    class PanelRaycaster: crate::UnityEngine::EventSystems::BaseRaycaster, marker = UnityObject {
        implements {
            crate::UnityEngine::UIElements::IRuntimePanelComponent,
        }
        fields {
            pub m_Panel: __il::Gc<crate::UnityEngine::UIElements::BaseRuntimePanel>,
        }
        methods {
            ctor fn New();
            inst fn OnPanelDestroyed();
            virtual(17) fn Raycast(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>, resultAppendList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::EventSystems::RaycastResult>>);
            inst fn RegisterCallbacks();
            inst fn UnregisterCallbacks();
            inst fn _ctor() = ".ctor";
            virtual(18) fn get_eventCamera() -> __il::Gc<crate::UnityEngine::Camera>;
            inst fn get_panel() -> __il::Gc<crate::UnityEngine::UIElements::IPanel>;
            virtual(21) fn get_renderOrderPriority() -> i32;
            inst fn get_selectableGameObject() -> __il::Gc<crate::UnityEngine::GameObject>;
            virtual(20) fn get_sortOrderPriority() -> i32;
            inst fn set_panel(value: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
        }
    }
}

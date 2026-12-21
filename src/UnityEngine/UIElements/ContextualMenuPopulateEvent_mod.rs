use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ContextualMenuPopulateEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ContextualMenuPopulateEvent", feature = "UnityEngine+UIElements+ContextualMenuPopulateEvent")]
    class ContextualMenuPopulateEvent: crate::UnityEngine::UIElements::MouseEventBase_1<__il::Gc<crate::UnityEngine::UIElements::ContextualMenuPopulateEvent>> {
        fields {
            pub _menu_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::DropdownMenu>,
            pub _triggerEvent_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::EventBase>,
            pub m_ContextualMenuManager: __il::Gc<crate::UnityEngine::UIElements::ContextualMenuManager>,
        }
        methods {
            static fn GetPooled(triggerEvent: __il::Gc<crate::UnityEngine::UIElements::EventBase>, menu: __il::Gc<crate::UnityEngine::UIElements::DropdownMenu>, target: __il::Gc<crate::UnityEngine::UIElements::IEventHandler>, menuManager: __il::Gc<crate::UnityEngine::UIElements::ContextualMenuManager>) -> __il::Gc<crate::UnityEngine::UIElements::ContextualMenuPopulateEvent>;
            virtual(13) fn Init();
            inst fn LocalInit();
            ctor fn New();
            virtual(9) fn PostDispatch(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            inst fn _ctor() = ".ctor";
            inst fn get_menu() -> __il::Gc<crate::UnityEngine::UIElements::DropdownMenu>;
            inst fn get_triggerEvent() -> __il::Gc<crate::UnityEngine::UIElements::EventBase>;
            inst fn set_menu(value: __il::Gc<crate::UnityEngine::UIElements::DropdownMenu>);
            inst fn set_triggerEvent(value: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
        }
    }
}

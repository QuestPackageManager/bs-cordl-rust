use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ContextualMenuManager")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ContextualMenuManager", feature = "UnityEngine+UIElements+ContextualMenuManager")]
    class ContextualMenuManager: __il::Il2CppObject, contract = ContextualMenuManager_Methods {
        fields {
            pub _displayMenuHandledOSX_k__BackingField: bool,
        }
        methods {
            inst fn AfterPointerUp();
            inst fn BeforePointerDown();
            virtual(4) fn CheckIfEventMatches(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>) -> bool;
            inst fn DisplayMenu_DropdownMenu1(triggerEvent: __il::Gc<crate::UnityEngine::UIElements::EventBase>, target: __il::Gc<crate::UnityEngine::UIElements::IEventHandler>, menu: __il::Gc<crate::UnityEngine::UIElements::DropdownMenu>) = "DisplayMenu";
            inst fn DisplayMenu_EventBase_IEventHandler0(triggerEvent: __il::Gc<crate::UnityEngine::UIElements::EventBase>, target: __il::Gc<crate::UnityEngine::UIElements::IEventHandler>) = "DisplayMenu";
            abstract(5) fn DoDisplayMenu(menu: __il::Gc<crate::UnityEngine::UIElements::DropdownMenu>, triggerEvent: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            ctor fn New();
            static fn ResetPointerDown(pointerId: i32);
            inst fn _ctor() = ".ctor";
            inst fn get_displayMenuHandledOSX() -> bool;
            inst fn set_displayMenuHandledOSX(value: bool);
        }
    }
}

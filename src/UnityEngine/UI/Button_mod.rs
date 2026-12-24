use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+Button")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "Button", feature = "UnityEngine+UI+Button")]
    class Button: crate::UnityEngine::UI::Selectable, marker = UnityObject {
        implements {
            crate::UnityEngine::EventSystems::IEventSystemHandler,
            crate::UnityEngine::EventSystems::IPointerClickHandler,
            crate::UnityEngine::EventSystems::ISubmitHandler,
        }
        fields {
            pub m_OnClick: __il::Gc<crate::UnityEngine::UI::Button_ButtonClickedEvent>,
        }
        types {
            #[cfg(feature = "UnityEngine+UI+Button+ButtonClickedEvent")]
            pub ButtonClickedEvent = crate::UnityEngine::UI::Button_ButtonClickedEvent;
        }
        methods {
            ctor fn New();
            inst fn OnFinishSubmit() -> __il::Gc<crate::System::Collections::IEnumerator>;
            virtual(41) fn OnPointerClick(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(42) fn OnSubmit(eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
            inst fn Press();
            inst fn _ctor() = ".ctor";
            inst fn get_onClick() -> __il::Gc<crate::UnityEngine::UI::Button_ButtonClickedEvent>;
            inst fn set_onClick(value: __il::Gc<crate::UnityEngine::UI::Button_ButtonClickedEvent>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+Button+ButtonClickedEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "Button/ButtonClickedEvent", feature = "UnityEngine+UI+Button+ButtonClickedEvent")]
    class Button_ButtonClickedEvent: crate::UnityEngine::Events::UnityEvent {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+EventSystemListener")]
cordl_type! {
    #[il2cpp("HMUI", "EventSystemListener", feature = "HMUI+EventSystemListener")]
    class EventSystemListener: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::UnityEngine::EventSystems::IEventSystemHandler,
            crate::UnityEngine::EventSystems::IPointerEnterHandler,
            crate::UnityEngine::EventSystems::IPointerExitHandler,
        }
        fields {
            pub pointerDidEnterEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::EventSystems::PointerEventData>>>,
            pub pointerDidExitEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::EventSystems::PointerEventData>>>,
        }
        methods {
            ctor fn New();
            inst fn OnPointerEnter(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn OnPointerExit(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn _ctor() = ".ctor";
            inst fn add_pointerDidEnterEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::EventSystems::PointerEventData>>>);
            inst fn add_pointerDidExitEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::EventSystems::PointerEventData>>>);
            inst fn remove_pointerDidEnterEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::EventSystems::PointerEventData>>>);
            inst fn remove_pointerDidExitEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::EventSystems::PointerEventData>>>);
        }
    }
}

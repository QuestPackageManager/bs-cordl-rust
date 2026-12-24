use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+EventTrigger")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "EventTrigger", feature = "UnityEngine+EventSystems+EventTrigger")]
    class EventTrigger: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::UnityEngine::EventSystems::IBeginDragHandler,
            crate::UnityEngine::EventSystems::ICancelHandler,
            crate::UnityEngine::EventSystems::IDeselectHandler,
            crate::UnityEngine::EventSystems::IDragHandler,
            crate::UnityEngine::EventSystems::IDropHandler,
            crate::UnityEngine::EventSystems::IEndDragHandler,
            crate::UnityEngine::EventSystems::IEventSystemHandler,
            crate::UnityEngine::EventSystems::IInitializePotentialDragHandler,
            crate::UnityEngine::EventSystems::IMoveHandler,
            crate::UnityEngine::EventSystems::IPointerClickHandler,
            crate::UnityEngine::EventSystems::IPointerDownHandler,
            crate::UnityEngine::EventSystems::IPointerEnterHandler,
            crate::UnityEngine::EventSystems::IPointerExitHandler,
            crate::UnityEngine::EventSystems::IPointerUpHandler,
            crate::UnityEngine::EventSystems::IScrollHandler,
            crate::UnityEngine::EventSystems::ISelectHandler,
            crate::UnityEngine::EventSystems::ISubmitHandler,
            crate::UnityEngine::EventSystems::IUpdateSelectedHandler,
        }
        fields {
            pub m_Delegates: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::EventSystems::EventTrigger_Entry>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+EventSystems+EventTrigger+Entry")]
            pub Entry = crate::UnityEngine::EventSystems::EventTrigger_Entry;
            #[cfg(feature = "UnityEngine+EventSystems+EventTrigger+TriggerEvent")]
            pub TriggerEvent = crate::UnityEngine::EventSystems::EventTrigger_TriggerEvent;
        }
        methods {
            inst fn Execute(id: crate::UnityEngine::EventSystems::EventTriggerType, eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
            ctor fn New();
            virtual(34) fn OnBeginDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(37) fn OnCancel(eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
            virtual(29) fn OnDeselect(eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
            virtual(23) fn OnDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(24) fn OnDrop(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(35) fn OnEndDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(33) fn OnInitializePotentialDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(31) fn OnMove(eventData: __il::Gc<crate::UnityEngine::EventSystems::AxisEventData>);
            virtual(27) fn OnPointerClick(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(25) fn OnPointerDown(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(21) fn OnPointerEnter(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(22) fn OnPointerExit(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(26) fn OnPointerUp(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(30) fn OnScroll(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(28) fn OnSelect(eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
            virtual(36) fn OnSubmit(eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
            virtual(32) fn OnUpdateSelected(eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
            inst fn _ctor() = ".ctor";
            inst fn get_delegates() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::EventSystems::EventTrigger_Entry>>>;
            inst fn get_triggers() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::EventSystems::EventTrigger_Entry>>>;
            inst fn set_delegates(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::EventSystems::EventTrigger_Entry>>>);
            inst fn set_triggers(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::EventSystems::EventTrigger_Entry>>>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+EventTrigger+Entry")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "EventTrigger/Entry", feature = "UnityEngine+EventSystems+EventTrigger+Entry")]
    class EventTrigger_Entry: __il::Il2CppObject {
        fields {
            pub eventID: crate::UnityEngine::EventSystems::EventTriggerType,
            pub callback: __il::Gc<crate::UnityEngine::EventSystems::EventTrigger_TriggerEvent>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+EventTrigger+TriggerEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "EventTrigger/TriggerEvent", feature = "UnityEngine+EventSystems+EventTrigger+TriggerEvent")]
    class EventTrigger_TriggerEvent: crate::UnityEngine::Events::UnityEvent_1<__il::Gc<crate::UnityEngine::EventSystems::BaseEventData>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}

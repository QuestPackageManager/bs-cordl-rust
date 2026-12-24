use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+EventBase")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "EventBase", feature = "UnityEngine+UIElements+EventBase")]
    class EventBase: __il::Il2CppObject, contract = EventBase_Methods {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _eventCategories_k__BackingField: i32,
            pub _timestamp_k__BackingField: i64,
            pub _eventId_k__BackingField: u64,
            pub _triggerEventId_k__BackingField: u64,
            pub _propagation_k__BackingField: crate::UnityEngine::UIElements::EventBase_EventPropagation,
            pub _lifeCycleStatus_k__BackingField: crate::UnityEngine::UIElements::EventBase_LifeCycleStatus,
            pub _elementTarget_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub _propagationPhase_k__BackingField: crate::UnityEngine::UIElements::PropagationPhase,
            pub m_CurrentTarget: __il::Gc<crate::UnityEngine::UIElements::IEventHandler>,
            pub m_ImguiEvent: __il::Gc<crate::UnityEngine::Event>,
            pub _originalMousePosition_k__BackingField: crate::UnityEngine::Vector2,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+EventBase+EventPropagation")]
            pub EventPropagation = crate::UnityEngine::UIElements::EventBase_EventPropagation;
            #[cfg(feature = "UnityEngine+UIElements+EventBase+LifeCycleStatus")]
            pub LifeCycleStatus = crate::UnityEngine::UIElements::EventBase_LifeCycleStatus;
        }
        methods {
            abstract(14) fn Acquire();
            inst fn AssignTimeStamp(_cordl_time: i64);
            virtual(10) fn Dispatch(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            abstract(15) fn Dispose();
            virtual(13) fn Init();
            inst fn LocalInit();
            inst fn MarkReceivedByDispatcher();
            ctor fn New_0();
            ctor fn New_EventCategory1(category: crate::UnityEngine::UIElements::EventCategory);
            virtual(8) fn PostDispatch_0() = "PostDispatch";
            virtual(9) fn PostDispatch_IPanel1(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>) = "PostDispatch";
            virtual(6) fn PreDispatch_0() = "PreDispatch";
            virtual(7) fn PreDispatch_IPanel1(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>) = "PreDispatch";
            static fn RegisterEventType() -> i64;
            inst fn SetTriggerEventId(id: u64);
            inst fn StopImmediatePropagation();
            inst fn StopPropagation();
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_EventCategory1(category: crate::UnityEngine::UIElements::EventCategory) = ".ctor";
            inst fn get_bubbles() -> bool;
            inst fn get_bubblesOrTricklesDown() -> bool;
            virtual(11) fn get_currentTarget() -> __il::Gc<crate::UnityEngine::UIElements::IEventHandler>;
            inst fn get_dispatch() -> bool;
            inst fn get_dispatched() -> bool;
            inst fn get_elementTarget() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_eventCategories() -> i32;
            inst fn get_eventId() -> u64;
            virtual(5) fn get_eventTypeId() -> i64;
            inst fn get_ignoreDisabledElements() -> bool;
            inst fn get_imguiEvent() -> __il::Gc<crate::UnityEngine::Event>;
            inst fn get_imguiEventIsValid() -> bool;
            inst fn get_isImmediatePropagationStopped() -> bool;
            inst fn get_isPropagationStopped() -> bool;
            inst fn get_lifeCycleStatus() -> crate::UnityEngine::UIElements::EventBase_LifeCycleStatus;
            inst fn get_originalMousePosition() -> crate::UnityEngine::Vector2;
            inst fn get_pooled() -> bool;
            inst fn get_processed() -> bool;
            inst fn get_processedByFocusController() -> bool;
            inst fn get_propagateToIMGUI() -> bool;
            inst fn get_propagation() -> crate::UnityEngine::UIElements::EventBase_EventPropagation;
            inst fn get_target() -> __il::Gc<crate::UnityEngine::UIElements::IEventHandler>;
            inst fn get_timestamp() -> i64;
            inst fn get_tricklesDown() -> bool;
            inst fn set_bubbles(value: bool);
            virtual(12) fn set_currentTarget(value: __il::Gc<crate::UnityEngine::UIElements::IEventHandler>);
            inst fn set_dispatch(value: bool);
            inst fn set_dispatched(value: bool);
            inst fn set_elementTarget(value: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn set_eventId(value: u64);
            inst fn set_ignoreDisabledElements(value: bool);
            inst fn set_imguiEvent(value: __il::Gc<crate::UnityEngine::Event>);
            inst fn set_imguiEventIsValid(value: bool);
            inst fn set_isImmediatePropagationStopped(value: bool);
            inst fn set_isPropagationStopped(value: bool);
            inst fn set_lifeCycleStatus(value: crate::UnityEngine::UIElements::EventBase_LifeCycleStatus);
            inst fn set_originalMousePosition(value: crate::UnityEngine::Vector2);
            inst fn set_pooled(value: bool);
            inst fn set_processed(value: bool);
            inst fn set_processedByFocusController(value: bool);
            inst fn set_propagateToIMGUI(value: bool);
            inst fn set_propagation(value: crate::UnityEngine::UIElements::EventBase_EventPropagation);
            inst fn set_propagationPhase(value: crate::UnityEngine::UIElements::PropagationPhase);
            inst fn set_target(value: __il::Gc<crate::UnityEngine::UIElements::IEventHandler>);
            inst fn set_timestamp(value: i64);
            inst fn set_tricklesDown(value: bool);
            inst fn set_triggerEventId(value: u64);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+EventBase+EventPropagation")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "EventBase/EventPropagation")]
    enum EventBase_EventPropagation: i32 {
        Bubbles = 1i32,
        BubblesOrTricklesDown = 3i32,
        IgnoreDisabledElements = 4i32,
        None = 0i32,
        TricklesDown = 2i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+EventBase+LifeCycleStatus")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "EventBase/LifeCycleStatus")]
    enum EventBase_LifeCycleStatus: i32 {
        Dispatched = 64i32,
        Dispatching = 4i32,
        IMGUIEventIsValid = 16i32,
        ImmediatePropagationStopped = 2i32,
        None = 0i32,
        Pooled = 8i32,
        Processed = 128i32,
        ProcessedByFocusController = 256i32,
        PropagateToIMGUI = 32i32,
        PropagationStopped = 1i32,
    }
}

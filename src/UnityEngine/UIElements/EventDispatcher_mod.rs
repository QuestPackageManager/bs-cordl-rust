use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+EventDispatcher")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "EventDispatcher", feature = "UnityEngine+UIElements+EventDispatcher")]
    class EventDispatcher: __il::Il2CppObject {
        fields {
            pub m_ClickDetector: __il::Gc<crate::UnityEngine::UIElements::ClickDetector>,
            pub m_Queue: __il::Gc<crate::System::Collections::Generic::Queue_1<crate::UnityEngine::UIElements::EventDispatcher_EventRecord>>,
            pub _pointerState_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::PointerDispatchState>,
            pub m_GateCount: u32,
            pub m_GateDepth: u32,
            pub m_DispatchStackFrame: i32,
            pub m_CurrentEvent: __il::Gc<crate::UnityEngine::UIElements::EventBase>,
            pub m_DispatchContexts: __il::Gc<crate::System::Collections::Generic::Stack_1<crate::UnityEngine::UIElements::EventDispatcher_DispatchContext>>,
            pub m_Immediate: bool,
            pub _processingEvents_k__BackingField: bool,
        }
        consts {
            k_MaxGateDepth: i32 = 500i32;
            k_NumberOfEventsWithEventInfo: i32 = 100i32;
            k_NumberOfEventsWithStackInfo: i32 = 10i32;
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+EventDispatcher+DispatchContext")]
            pub DispatchContext = crate::UnityEngine::UIElements::EventDispatcher_DispatchContext;
            #[cfg(feature = "UnityEngine+UIElements+EventDispatcher+EventRecord")]
            pub EventRecord = crate::UnityEngine::UIElements::EventDispatcher_EventRecord;
        }
        methods {
            inst fn CloseGate();
            static fn CreateDefault() -> __il::Gc<crate::UnityEngine::UIElements::EventDispatcher>;
            inst fn Dispatch(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>, dispatchMode: crate::UnityEngine::UIElements::DispatchMode);
            inst fn HandleRecursiveState(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>) -> bool;
            ctor fn New();
            inst fn OpenGate();
            inst fn ProcessEvent(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            inst fn ProcessEventQueue();
            inst fn _ctor() = ".ctor";
            inst fn get_dispatchImmediately() -> bool;
            inst fn get_pointerState() -> __il::Gc<crate::UnityEngine::UIElements::PointerDispatchState>;
            inst fn set_processingEvents(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+EventDispatcher+DispatchContext")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "EventDispatcher/DispatchContext", feature = "UnityEngine+UIElements+EventDispatcher+DispatchContext")]
    struct EventDispatcher_DispatchContext {
        fields {
            pub m_GateCount: u32,
            pub m_Queue: __il::Gc<crate::System::Collections::Generic::Queue_1<crate::UnityEngine::UIElements::EventDispatcher_EventRecord>>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+EventDispatcher+EventRecord")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "EventDispatcher/EventRecord", feature = "UnityEngine+UIElements+EventDispatcher+EventRecord")]
    struct EventDispatcher_EventRecord {
        fields {
            pub m_Event: __il::Gc<crate::UnityEngine::UIElements::EventBase>,
            pub m_Panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>,
        }
    }
}

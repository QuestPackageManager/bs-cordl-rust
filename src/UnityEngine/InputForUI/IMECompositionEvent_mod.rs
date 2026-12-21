use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+IMECompositionEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "IMECompositionEvent", feature = "UnityEngine+InputForUI+IMECompositionEvent")]
    struct IMECompositionEvent {
        implements {
            crate::UnityEngine::InputForUI::IEventProperties,
        }
        fields {
            pub compositionString: __il::Gc<__il::Il2CppString>,
            pub _timestamp_k__BackingField: crate::Unity::IntegerTime::DiscreteTime,
            pub _eventSource_k__BackingField: crate::UnityEngine::InputForUI::EventSource,
            pub _playerId_k__BackingField: u32,
            pub _eventModifiers_k__BackingField: crate::UnityEngine::InputForUI::EventModifiers,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_eventModifiers() -> crate::UnityEngine::InputForUI::EventModifiers;
            inst fn get_eventSource() -> crate::UnityEngine::InputForUI::EventSource;
            inst fn set_eventModifiers(value: crate::UnityEngine::InputForUI::EventModifiers);
            inst fn set_eventSource(value: crate::UnityEngine::InputForUI::EventSource);
            inst fn set_playerId(value: u32);
            inst fn set_timestamp(value: crate::Unity::IntegerTime::DiscreteTime);
        }
    }
}

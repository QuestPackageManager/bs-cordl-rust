use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+NavigationEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "NavigationEvent", feature = "UnityEngine+InputForUI+NavigationEvent")]
    struct NavigationEvent {
        implements {
            crate::UnityEngine::InputForUI::IEventProperties,
        }
        fields {
            pub _cordl_type: crate::UnityEngine::InputForUI::NavigationEvent_Type,
            pub direction: crate::UnityEngine::InputForUI::NavigationEvent_Direction,
            pub shouldBeUsed: bool,
            pub _timestamp_k__BackingField: crate::Unity::IntegerTime::DiscreteTime,
            pub _eventSource_k__BackingField: crate::UnityEngine::InputForUI::EventSource,
            pub _playerId_k__BackingField: u32,
            pub _eventModifiers_k__BackingField: crate::UnityEngine::InputForUI::EventModifiers,
        }
        types {
            #[cfg(feature = "UnityEngine+InputForUI+NavigationEvent+Direction")]
            pub Direction = crate::UnityEngine::InputForUI::NavigationEvent_Direction;
            #[cfg(feature = "UnityEngine+InputForUI+NavigationEvent+Type")]
            pub Type = crate::UnityEngine::InputForUI::NavigationEvent_Type;
        }
        methods {
            static fn DetermineMoveDirection(vec: crate::UnityEngine::Vector2, deadZone: f32) -> crate::UnityEngine::InputForUI::NavigationEvent_Direction;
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
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+NavigationEvent+Direction")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "NavigationEvent/Direction")]
    enum NavigationEvent_Direction: i32 {
        Down = 4i32,
        Left = 1i32,
        Next = 5i32,
        None = 0i32,
        Previous = 6i32,
        Right = 3i32,
        Up = 2i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+NavigationEvent+Type")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "NavigationEvent/Type")]
    enum NavigationEvent_Type: i32 {
        Cancel = 3i32,
        Move = 1i32,
        Submit = 2i32,
    }
}

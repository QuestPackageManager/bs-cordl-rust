use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+IEventProperties")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "IEventProperties", feature = "UnityEngine+InputForUI+IEventProperties")]
    interface IEventProperties, contract = IEventProperties_Methods {
        methods {
            virtual(1) fn get_eventModifiers() -> crate::UnityEngine::InputForUI::EventModifiers;
            virtual(0) fn get_eventSource() -> crate::UnityEngine::InputForUI::EventSource;
        }
    }
}

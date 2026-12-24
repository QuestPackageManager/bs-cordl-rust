use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+EventSanitizer")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "EventSanitizer", feature = "UnityEngine+InputForUI+EventSanitizer")]
    struct EventSanitizer {
        fields {
            pub _sanitizers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputForUI::EventSanitizer_IEventSanitizer>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+InputForUI+EventSanitizer+IEventSanitizer")]
            IEventSanitizer = crate::UnityEngine::InputForUI::EventSanitizer_IEventSanitizer;
        }
        methods {
            inst fn AfterProviderUpdate();
            inst fn BeforeProviderUpdate();
            inst fn Inspect(ev: __il::ByRef<crate::UnityEngine::InputForUI::Event>);
            inst fn Reset();
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+EventSanitizer+IEventSanitizer")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "EventSanitizer/IEventSanitizer", feature = "UnityEngine+InputForUI+EventSanitizer+IEventSanitizer")]
    interface EventSanitizer_IEventSanitizer, contract = EventSanitizer_IEventSanitizer_Methods {
        methods {
            virtual(2) fn AfterProviderUpdate();
            virtual(1) fn BeforeProviderUpdate();
            virtual(3) fn Inspect(ev: __il::ByRef<crate::UnityEngine::InputForUI::Event>);
            virtual(0) fn Reset();
        }
    }
}

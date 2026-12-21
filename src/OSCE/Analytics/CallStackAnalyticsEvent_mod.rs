use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OSCE+Analytics+CallStackAnalyticsEvent")]
cordl_type! {
    #[il2cpp("OSCE.Analytics", "CallStackAnalyticsEvent", feature = "OSCE+Analytics+CallStackAnalyticsEvent")]
    class CallStackAnalyticsEvent: crate::OSCE::Analytics::UserSessionAnalyticsEvent {
        fields {
            pub build_id: __il::Gc<__il::Il2CppString>,
            pub environment: __il::Gc<__il::Il2CppString>,
            pub event_message: __il::Gc<__il::Il2CppString>,
            pub call_stack: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(13) fn ApplyBasicFields(manager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>);
            virtual(7) fn GetIDType() -> crate::GlobalNamespace::IDType;
            ctor fn New();
            virtual(10) fn ReturnEventToPool();
            virtual(9) fn ReturnedToPool();
            inst fn _ctor() = ".ctor";
        }
    }
}

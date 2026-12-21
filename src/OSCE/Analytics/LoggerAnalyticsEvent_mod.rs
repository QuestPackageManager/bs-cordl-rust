use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OSCE+Analytics+LoggerAnalyticsEvent")]
cordl_type! {
    #[il2cpp("OSCE.Analytics", "LoggerAnalyticsEvent", feature = "OSCE+Analytics+LoggerAnalyticsEvent")]
    struct LoggerAnalyticsEvent {
        fields {
            pub logger: __il::Gc<__il::Il2CppString>,
            pub analytics_event: __il::Gc<__il::Il2CppString>,
        }
    }
}

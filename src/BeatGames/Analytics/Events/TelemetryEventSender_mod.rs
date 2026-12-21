use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatGames+Analytics+Events+TelemetryEventSender")]
cordl_type! {
    #[il2cpp("BeatGames.Analytics.Events", "TelemetryEventSender", feature = "BeatGames+Analytics+Events+TelemetryEventSender")]
    class TelemetryEventSender: __il::Il2CppObject {
        fields {
            pub _analyticsManager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>,
        }
        methods {
            ctor fn New(analyticsManager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>);
            inst fn SendTelemetryEvent(eventName: __il::Gc<__il::Il2CppString>, eventFamily: __il::Gc<__il::Il2CppString>, stringValue: __il::Gc<__il::Il2CppString>, intValue: i32, durationMS: i32, tags: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            inst fn _ctor(analyticsManager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>) = ".ctor";
        }
    }
}

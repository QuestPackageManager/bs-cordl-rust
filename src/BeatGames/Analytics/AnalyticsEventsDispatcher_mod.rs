use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatGames+Analytics+AnalyticsEventsDispatcher")]
cordl_type! {
    #[il2cpp("BeatGames.Analytics", "AnalyticsEventsDispatcher", feature = "BeatGames+Analytics+AnalyticsEventsDispatcher")]
    class AnalyticsEventsDispatcher: __il::Il2CppObject {
        fields {
            pub _navigationEventSender: __il::Gc<crate::BeatGames::Analytics::NavigationEventSender>,
            pub _sessionEventSender: __il::Gc<crate::BeatGames::Analytics::Events::SessionEventSender>,
            pub _analyticsManager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>,
            pub _telemetryEventSender: __il::Gc<crate::BeatGames::Analytics::Events::TelemetryEventSender>,
        }
        methods {
            ctor fn New(analyticsManager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>, oculusAuthToken: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(analyticsManager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>, oculusAuthToken: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Navigation() -> __il::Gc<crate::BeatGames::Analytics::NavigationEventSender>;
            inst fn get_Session() -> __il::Gc<crate::BeatGames::Analytics::Events::SessionEventSender>;
            inst fn get_Telemetry() -> __il::Gc<crate::BeatGames::Analytics::Events::TelemetryEventSender>;
        }
    }
}

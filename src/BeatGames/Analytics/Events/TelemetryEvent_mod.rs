use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatGames+Analytics+Events+TelemetryEvent")]
cordl_type! {
    #[il2cpp("BeatGames.Analytics.Events", "TelemetryEvent", feature = "BeatGames+Analytics+Events+TelemetryEvent")]
    class TelemetryEvent: crate::OSCE::Analytics::BaseAnalyticsEvent {
        fields {
            pub event: __il::Gc<__il::Il2CppString>,
            pub event_time: i64,
            pub event_family: __il::Gc<__il::Il2CppString>,
            pub duration_ms: i64,
            pub value_string: __il::Gc<__il::Il2CppString>,
            pub value_int: i64,
            pub device_type: __il::Gc<__il::Il2CppString>,
            pub vros_major_version: i32,
            pub runtime_platform: __il::Gc<__il::Il2CppString>,
            pub client_version: __il::Gc<__il::Il2CppString>,
            pub game_client_session_id: __il::Gc<__il::Il2CppString>,
            pub session_time: i64,
            pub session_order: i64,
            pub time_since_session_start: i64,
            pub tags: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            virtual(13) fn ApplyBasicFields(manager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>);
            virtual(12) fn ApplyTime(manager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>, timestamp: i32);
            virtual(7) fn GetIDType() -> crate::GlobalNamespace::IDType;
            ctor fn New();
            virtual(10) fn ReturnEventToPool();
            inst fn _ctor() = ".ctor";
        }
    }
}

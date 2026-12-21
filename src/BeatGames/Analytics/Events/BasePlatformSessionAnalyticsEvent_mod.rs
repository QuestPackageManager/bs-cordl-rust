use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatGames+Analytics+Events+BasePlatformSessionAnalyticsEvent")]
cordl_type! {
    #[il2cpp("BeatGames.Analytics.Events", "BasePlatformSessionAnalyticsEvent", feature = "BeatGames+Analytics+Events+BasePlatformSessionAnalyticsEvent")]
    class BasePlatformSessionAnalyticsEvent: crate::OSCE::Analytics::UserSessionAnalyticsEvent, fields_at = 0x44 {
        fields {
            pub event_time: f32,
            pub client_version: __il::Gc<__il::Il2CppString>,
            pub game_client_session_id: __il::Gc<__il::Il2CppString>,
            pub runtime_platform: __il::Gc<__il::Il2CppString>,
            pub vros_major_version: i32,
            pub device_type: __il::Gc<__il::Il2CppString>,
            pub time_since_session_start: i64,
        }
        methods {
            virtual(13) fn ApplyBasicFields(manager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>);
            virtual(12) fn ApplyTime(manager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>, timestamp: i32);
            virtual(8) fn EventRequiresAnalyticsID() -> bool;
            virtual(7) fn GetIDType() -> crate::GlobalNamespace::IDType;
            ctor fn New();
            virtual(9) fn ReturnedToPool();
            inst fn _ctor() = ".ctor";
        }
    }
}

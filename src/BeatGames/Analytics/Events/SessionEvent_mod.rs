use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatGames+Analytics+Events+SessionEvent")]
cordl_type! {
    #[il2cpp("BeatGames.Analytics.Events", "SessionEvent", feature = "BeatGames+Analytics+Events+SessionEvent")]
    class SessionEvent: crate::BeatGames::Analytics::Events::BasePlatformSessionAnalyticsEvent {
        fields {
            pub event_type: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(7) fn GetIDType() -> crate::GlobalNamespace::IDType;
            ctor fn New();
            virtual(10) fn ReturnEventToPool();
            virtual(9) fn ReturnedToPool();
            inst fn _ctor() = ".ctor";
        }
    }
}

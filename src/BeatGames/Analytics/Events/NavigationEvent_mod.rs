use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatGames+Analytics+Events+NavigationEvent")]
cordl_type! {
    #[il2cpp("BeatGames.Analytics.Events", "NavigationEvent", feature = "BeatGames+Analytics+Events+NavigationEvent")]
    class NavigationEvent: crate::BeatGames::Analytics::Events::BasePlatformSessionAnalyticsEvent {
        fields {
            pub button_id: __il::Gc<__il::Il2CppString>,
            pub screen_id: __il::Gc<__il::Il2CppString>,
            pub content_id: __il::Gc<__il::Il2CppString>,
            pub event: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            virtual(10) fn ReturnEventToPool();
            virtual(9) fn ReturnedToPool();
            inst fn SetEventData(buttonID: __il::Gc<__il::Il2CppString>, screenID: __il::Gc<__il::Il2CppString>, contentID: __il::Gc<__il::Il2CppString>, eventType: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatGames+Analytics+NavigationEventSender")]
cordl_type! {
    #[il2cpp("BeatGames.Analytics", "NavigationEventSender", feature = "BeatGames+Analytics+NavigationEventSender")]
    class NavigationEventSender: __il::Il2CppObject {
        fields {
            pub _analyticsManager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>,
        }
        methods {
            ctor fn New(analyticsManager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>);
            inst fn SendButtonClick(buttonID: __il::Gc<__il::Il2CppString>, screenID: __il::Gc<__il::Il2CppString>);
            inst fn SendScreenImpression(screenID: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(analyticsManager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>) = ".ctor";
        }
    }
}

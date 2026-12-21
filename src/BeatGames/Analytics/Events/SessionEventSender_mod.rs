use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatGames+Analytics+Events+SessionEventSender")]
cordl_type! {
    #[il2cpp("BeatGames.Analytics.Events", "SessionEventSender", feature = "BeatGames+Analytics+Events+SessionEventSender")]
    class SessionEventSender: __il::Il2CppObject {
        fields {
            pub _analyticsManager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>,
        }
        methods {
            ctor fn New(analyticsManager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>);
            inst fn SendSessionFinish();
            inst fn SendSessionStart();
            inst fn _ctor(analyticsManager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>) = ".ctor";
        }
    }
}

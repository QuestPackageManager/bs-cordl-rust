use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_BeatSaber+Analytics+Gameplay+EventSenders+BlockLevelGameplayEventSender"
)]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Gameplay.EventSenders", "BlockLevelGameplayEventSender", feature = "BeatSaber+Analytics+Gameplay+EventSenders+BlockLevelGameplayEventSender")]
    class BlockLevelGameplayEventSender: crate::BeatSaber::Analytics::Gameplay::EventSenders::EventSenderBase {
        implements {
            crate::BeatSaber::Analytics::Gameplay::EventSenders::IBlockLevelGameplayEventSender,
        }
        fields {
            pub _eventsBuilderFactory: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventsBuilderFactory>,
        }
        methods {
            ctor fn New(analyticsManager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>, eventsBuilderFactory: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventsBuilderFactory>);
            inst fn SendBlockLevelGameplayEvent(levelData: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapLevelData>, blockLevelJSON: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(analyticsManager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>, eventsBuilderFactory: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventsBuilderFactory>) = ".ctor";
        }
    }
}

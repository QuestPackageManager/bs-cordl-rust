use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_BeatSaber+Analytics+Gameplay+EventSenders+NoopBlockLevelGameplayEventSender"
)]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Gameplay.EventSenders", "NoopBlockLevelGameplayEventSender", feature = "BeatSaber+Analytics+Gameplay+EventSenders+NoopBlockLevelGameplayEventSender")]
    class NoopBlockLevelGameplayEventSender: __il::Il2CppObject {
        implements {
            crate::BeatSaber::Analytics::Gameplay::EventSenders::IBlockLevelGameplayEventSender,
        }
        methods {
            ctor fn New();
            inst fn SendBlockLevelGameplayEvent(levelData: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapLevelData>, blockLevelJSON: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
        }
    }
}

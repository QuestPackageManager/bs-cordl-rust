use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_BeatSaber+Analytics+Gameplay+EventSenders+IBlockLevelGameplayEventSender"
)]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Gameplay.EventSenders", "IBlockLevelGameplayEventSender", feature = "BeatSaber+Analytics+Gameplay+EventSenders+IBlockLevelGameplayEventSender")]
    interface IBlockLevelGameplayEventSender, contract = IBlockLevelGameplayEventSender_Methods {
        methods {
            virtual(0) fn SendBlockLevelGameplayEvent(levelData: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapLevelData>, blockLevelJSON: __il::Gc<__il::Il2CppString>);
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Main+Leaderboards+QueryLeaderboardTopN")]
cordl_type! {
    #[il2cpp("BeatSaber.Main.Leaderboards", "QueryLeaderboardTopN", feature = "BeatSaber+Main+Leaderboards+QueryLeaderboardTopN")]
    class QueryLeaderboardTopN: crate::OculusStudios::GraphQL::Client::QueryRequest {
        consts {
            kDefaultAmountEntries: i64 = 10i64;
        }
        methods {
            static fn CreateQuery(key: crate::GlobalNamespace::BeatmapKey, modifiers: crate::GlobalNamespace::GameplayModifierMask, amountEntries: i64, order: __il::Gc<crate::BeatSaber::Main::GraphQL::InputTypes::XOCBeatGamesBeatmapLeaderboardEntryOrder>) -> __il::Gc<crate::BeatSaber::Main::GraphQL::Queries::BSLeaderboardTopN>;
            ctor fn New(key: crate::GlobalNamespace::BeatmapKey, modifiers: crate::GlobalNamespace::GameplayModifierMask, amountEntries: i64, order: __il::Gc<crate::BeatSaber::Main::GraphQL::InputTypes::XOCBeatGamesBeatmapLeaderboardEntryOrder>);
            inst fn _ctor(key: crate::GlobalNamespace::BeatmapKey, modifiers: crate::GlobalNamespace::GameplayModifierMask, amountEntries: i64, order: __il::Gc<crate::BeatSaber::Main::GraphQL::InputTypes::XOCBeatGamesBeatmapLeaderboardEntryOrder>) = ".ctor";
        }
    }
}

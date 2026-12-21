use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Main+Leaderboards+QueryLeaderboardAroundMe")]
cordl_type! {
    #[il2cpp("BeatSaber.Main.Leaderboards", "QueryLeaderboardAroundMe", feature = "BeatSaber+Main+Leaderboards+QueryLeaderboardAroundMe")]
    class QueryLeaderboardAroundMe: crate::OculusStudios::GraphQL::Client::QueryRequest {
        consts {
            kDefaultAmountEntries: i64 = 10i64;
        }
        methods {
            static fn CreateQuery(userId: __il::Gc<__il::Il2CppString>, key: crate::GlobalNamespace::BeatmapKey, modifiers: crate::GlobalNamespace::GameplayModifierMask, amountEntries: i64, order: __il::Gc<crate::BeatSaber::Main::GraphQL::InputTypes::XOCBeatGamesBeatmapLeaderboardEntryOrder>) -> __il::Gc<crate::BeatSaber::Main::GraphQL::Queries::BSLeaderboardAroundMe>;
            ctor fn New(userId: __il::Gc<__il::Il2CppString>, key: crate::GlobalNamespace::BeatmapKey, modifiers: crate::GlobalNamespace::GameplayModifierMask, amountEntries: i64, order: __il::Gc<crate::BeatSaber::Main::GraphQL::InputTypes::XOCBeatGamesBeatmapLeaderboardEntryOrder>);
            inst fn _ctor(userId: __il::Gc<__il::Il2CppString>, key: crate::GlobalNamespace::BeatmapKey, modifiers: crate::GlobalNamespace::GameplayModifierMask, amountEntries: i64, order: __il::Gc<crate::BeatSaber::Main::GraphQL::InputTypes::XOCBeatGamesBeatmapLeaderboardEntryOrder>) = ".ctor";
        }
    }
}

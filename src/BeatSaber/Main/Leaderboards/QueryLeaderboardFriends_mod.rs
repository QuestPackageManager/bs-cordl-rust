use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Main+Leaderboards+QueryLeaderboardFriends")]
cordl_type! {
    #[il2cpp("BeatSaber.Main.Leaderboards", "QueryLeaderboardFriends", feature = "BeatSaber+Main+Leaderboards+QueryLeaderboardFriends")]
    class QueryLeaderboardFriends: crate::OculusStudios::GraphQL::Client::QueryRequest {
        consts {
            kDefaultAmountEntries: i64 = 10i64;
        }
        methods {
            static fn CreateQuery(userId: __il::Gc<__il::Il2CppString>, key: crate::GlobalNamespace::BeatmapKey, modifiers: crate::GlobalNamespace::GameplayModifierMask, amountEntries: i64, order: __il::Gc<crate::BeatSaber::Main::GraphQL::InputTypes::XOCBeatGamesBeatmapLeaderboardEntryOrder>) -> __il::Gc<crate::BeatSaber::Main::GraphQL::Queries::BSLeaderboardFriends>;
            ctor fn New(userId: __il::Gc<__il::Il2CppString>, key: crate::GlobalNamespace::BeatmapKey, modifiers: crate::GlobalNamespace::GameplayModifierMask, amountEntries: i64, order: __il::Gc<crate::BeatSaber::Main::GraphQL::InputTypes::XOCBeatGamesBeatmapLeaderboardEntryOrder>);
            inst fn _ctor(userId: __il::Gc<__il::Il2CppString>, key: crate::GlobalNamespace::BeatmapKey, modifiers: crate::GlobalNamespace::GameplayModifierMask, amountEntries: i64, order: __il::Gc<crate::BeatSaber::Main::GraphQL::InputTypes::XOCBeatGamesBeatmapLeaderboardEntryOrder>) = ".ctor";
        }
    }
}

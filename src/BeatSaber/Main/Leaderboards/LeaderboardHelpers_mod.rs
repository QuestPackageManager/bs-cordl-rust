use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Main+Leaderboards+LeaderboardHelpers")]
cordl_type! {
    #[il2cpp("BeatSaber.Main.Leaderboards", "LeaderboardHelpers", feature = "BeatSaber+Main+Leaderboards+LeaderboardHelpers")]
    class LeaderboardHelpers: __il::Il2CppObject {
        methods {
            static fn ConvertCharacteristic(characteristicName: __il::Gc<__il::Il2CppString>) -> crate::BeatSaber::Main::GraphQL::Enums::XOCBeatGamesBeatmapCharacteristic;
            static fn ConvertDifficulty(difficulty: crate::GlobalNamespace::BeatmapDifficulty) -> crate::BeatSaber::Main::GraphQL::Enums::XOCBeatGamesBeatmapDifficulty;
        }
    }
}

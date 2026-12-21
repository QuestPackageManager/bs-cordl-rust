use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Main+Leaderboards+UpsertLeaderboardEntryMutation")]
cordl_type! {
    #[il2cpp("BeatSaber.Main.Leaderboards", "UpsertLeaderboardEntryMutation", feature = "BeatSaber+Main+Leaderboards+UpsertLeaderboardEntryMutation")]
    class UpsertLeaderboardEntryMutation: crate::OculusStudios::GraphQL::Client::MutationRequest_1<__il::Gc<crate::BeatSaber::Main::GraphQL::InputTypes::XOCBeatGamesBeatmapLeaderboardEntryUpsertData>> {
        methods {
            static fn ConvertInputData(levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>, beatmapKey: crate::GlobalNamespace::BeatmapKey, modifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>) -> __il::Gc<crate::BeatSaber::Main::GraphQL::InputTypes::XOCBeatGamesBeatmapLeaderboardEntryUpsertData>;
            ctor fn New(results: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>, beatmapKey: crate::GlobalNamespace::BeatmapKey, modifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>);
            inst fn _ctor(results: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>, beatmapKey: crate::GlobalNamespace::BeatmapKey, modifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>) = ".ctor";
        }
    }
}

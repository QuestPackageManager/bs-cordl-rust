use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LevelFilter")]
cordl_type! {
    #[il2cpp("", "LevelFilter", feature = "LevelFilter")]
    struct LevelFilter {
        fields {
            pub songOwned: bool,
            pub songNotOwned: bool,
            pub songUnplayed: bool,
            pub difficulties: crate::GlobalNamespace::BeatmapDifficultyMask,
            pub songPacks: crate::GlobalNamespace::SongPackMask,
            pub characteristicSerializedName: __il::Gc<__il::Il2CppString>,
            pub minBpm: f32,
            pub maxBpm: f32,
            pub sensitivity: crate::GlobalNamespace::PlayerSensitivityFlag,
            pub searchText: __il::Gc<__il::Il2CppString>,
            pub limitIds: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            static fn CleanText(s: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn FilterLevelByText(levels: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::BeatmapLevel>>>, searchTerms: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::BeatmapLevel>>>;
            static fn FilterLevelsAsync_IEnumerable_1_1(beatmapLevels: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::BeatmapLevel>>>, filter: crate::GlobalNamespace::LevelFilter, gameplayType: crate::GlobalNamespace::GameplayType, playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>, levelsModel: __il::Gc<crate::GlobalNamespace::IEntitlementModel>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapLevel>>>>> = "FilterLevelsAsync";
            static fn FilterLevelsAsync_Il2CppArray0(packs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>, filter: crate::GlobalNamespace::LevelFilter, gameplayType: crate::GlobalNamespace::GameplayType, playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>, levelsModel: __il::Gc<crate::GlobalNamespace::IEntitlementModel>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapLevel>>>>> = "FilterLevelsAsync";
            static fn IsWithoutFilter(filter: __il::ByRef<crate::GlobalNamespace::LevelFilter>, ignoreFilterBySongs: bool) -> bool;
            static fn _FilterLevelByText_g__CalculateMatchScore_15_1(levelString: __il::Gc<__il::Il2CppString>, searchTerms: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> i32 = "<FilterLevelByText>g__CalculateMatchScore|15_1";
            static fn _FilterLevelsAsync_g__HasPlayedAnyDifficulty_14_0(level: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, gameplayType: crate::GlobalNamespace::GameplayType, playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>) -> bool = "<FilterLevelsAsync>g__HasPlayedAnyDifficulty|14_0";
            static fn _FilterLevelsAsync_g__MatchesCharacteristic_14_1(beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, gameplayType: crate::GlobalNamespace::GameplayType, characteristicFilter: __il::Gc<__il::Il2CppString>) -> bool = "<FilterLevelsAsync>g__MatchesCharacteristic|14_1";
            static fn _FilterLevelsAsync_g__MatchesDifficulty_14_2(beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, gameplayType: crate::GlobalNamespace::GameplayType, difficultyFilter: crate::GlobalNamespace::BeatmapDifficultyMask, characteristicFilter: __il::Gc<__il::Il2CppString>) -> bool = "<FilterLevelsAsync>g__MatchesDifficulty|14_2";
        }
    }
}

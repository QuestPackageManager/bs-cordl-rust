use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerLevelStatsData")]
cordl_type! {
    #[il2cpp("", "PlayerLevelStatsData", feature = "PlayerLevelStatsData")]
    class PlayerLevelStatsData: __il::Il2CppObject {
        fields {
            pub _highScore: i32,
            pub _maxCombo: i32,
            pub _fullCombo: bool,
            pub _maxRank: crate::GlobalNamespace::RankModel_Rank,
            pub _validScore: bool,
            pub _playCount: i32,
            pub _levelID: __il::Gc<__il::Il2CppString>,
            pub _difficulty: crate::GlobalNamespace::BeatmapDifficulty,
            pub _beatmapCharacteristic: crate::GlobalNamespace::BeatmapCharacteristic,
        }
        methods {
            inst fn GetBeatmapKey() -> crate::GlobalNamespace::BeatmapKey;
            inst fn IncreaseNumberOfGameplays();
            ctor fn New_ByRef0(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>);
            ctor fn New_Il2CppString_BeatmapDifficulty_BeatmapCharacteristic1(levelID: __il::Gc<__il::Il2CppString>, difficulty: crate::GlobalNamespace::BeatmapDifficulty, beatmapCharacteristic: crate::GlobalNamespace::BeatmapCharacteristic);
            ctor fn New_Il2CppString_BeatmapDifficulty_BeatmapCharacteristic_i32_i32__cordl_bool_RankModel_Rank__cordl_bool_i32_2(levelID: __il::Gc<__il::Il2CppString>, difficulty: crate::GlobalNamespace::BeatmapDifficulty, beatmapCharacteristic: crate::GlobalNamespace::BeatmapCharacteristic, highScore: i32, maxCombo: i32, fullCombo: bool, maxRank: crate::GlobalNamespace::RankModel_Rank, validScore: bool, playCount: i32);
            inst fn UpdateScoreData(score: i32, maxCombo: i32, fullCombo: bool, rank: crate::GlobalNamespace::RankModel_Rank);
            inst fn _ctor_ByRef0(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>) = ".ctor";
            inst fn _ctor_Il2CppString_BeatmapDifficulty_BeatmapCharacteristic1(levelID: __il::Gc<__il::Il2CppString>, difficulty: crate::GlobalNamespace::BeatmapDifficulty, beatmapCharacteristic: crate::GlobalNamespace::BeatmapCharacteristic) = ".ctor";
            inst fn _ctor_Il2CppString_BeatmapDifficulty_BeatmapCharacteristic_i32_i32__cordl_bool_RankModel_Rank__cordl_bool_i32_2(levelID: __il::Gc<__il::Il2CppString>, difficulty: crate::GlobalNamespace::BeatmapDifficulty, beatmapCharacteristic: crate::GlobalNamespace::BeatmapCharacteristic, highScore: i32, maxCombo: i32, fullCombo: bool, maxRank: crate::GlobalNamespace::RankModel_Rank, validScore: bool, playCount: i32) = ".ctor";
            inst fn get_beatmapCharacteristic() -> crate::GlobalNamespace::BeatmapCharacteristic;
            inst fn get_difficulty() -> crate::GlobalNamespace::BeatmapDifficulty;
            inst fn get_fullCombo() -> bool;
            inst fn get_gameplayType() -> crate::GlobalNamespace::GameplayType;
            inst fn get_highScore() -> i32;
            inst fn get_levelID() -> __il::Gc<__il::Il2CppString>;
            inst fn get_maxCombo() -> i32;
            inst fn get_maxRank() -> crate::GlobalNamespace::RankModel_Rank;
            inst fn get_playCount() -> i32;
            inst fn get_validScore() -> bool;
        }
    }
}

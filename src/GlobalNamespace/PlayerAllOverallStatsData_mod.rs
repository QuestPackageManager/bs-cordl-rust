use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerAllOverallStatsData")]
cordl_type! {
    #[il2cpp("", "PlayerAllOverallStatsData", feature = "PlayerAllOverallStatsData")]
    class PlayerAllOverallStatsData: __il::Il2CppObject {
        fields {
            pub _campaignOverallStatsData_k__BackingField: __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData_PlayerOverallStatsData>,
            pub _soloFreePlayOverallStatsData_k__BackingField: __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData_PlayerOverallStatsData>,
            pub _partyFreePlayOverallStatsData_k__BackingField: __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData_PlayerOverallStatsData>,
            pub _onlinePlayOverallStatsData_k__BackingField: __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData_PlayerOverallStatsData>,
            pub didUpdateSoloFreePlayOverallStatsDataEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::LevelCompletionResults>, crate::GlobalNamespace::BeatmapDifficulty>>,
            pub didUpdatePartyFreePlayOverallStatsDataEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::LevelCompletionResults>, crate::GlobalNamespace::BeatmapDifficulty>>,
            pub didUpdateCampaignOverallStatsDataEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MissionCompletionResults>, __il::Gc<crate::GlobalNamespace::IMissionNode>>>,
        }
        types {
            #[cfg(feature = "PlayerAllOverallStatsData+PlayerOverallStatsData")]
            pub PlayerOverallStatsData = crate::GlobalNamespace::PlayerAllOverallStatsData_PlayerOverallStatsData;
        }
        methods {
            ctor fn New_0();
            ctor fn New_PlayerAllOverallStatsData_PlayerOverallStatsData_PlayerAllOverallStatsData_PlayerOverallStatsData_PlayerAllOverallStatsData_PlayerOverallStatsData_PlayerAllOverallStatsData_PlayerOverallStatsData1(campaignOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData_PlayerOverallStatsData>, soloFreePlayOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData_PlayerOverallStatsData>, partyFreePlayOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData_PlayerOverallStatsData>, onlinePlayOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData_PlayerOverallStatsData>);
            inst fn UpdateCampaignOverallStatsData(missionCompletionResults: __il::Gc<crate::GlobalNamespace::MissionCompletionResults>, missionNode: __il::Gc<crate::GlobalNamespace::IMissionNode>);
            inst fn UpdateOnlinePlayOverallStatsData(levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>);
            inst fn UpdatePartyFreePlayOverallStatsData(levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>, beatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty);
            inst fn UpdateSoloFreePlayOverallStatsData(levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>, beatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_PlayerAllOverallStatsData_PlayerOverallStatsData_PlayerAllOverallStatsData_PlayerOverallStatsData_PlayerAllOverallStatsData_PlayerOverallStatsData_PlayerAllOverallStatsData_PlayerOverallStatsData1(campaignOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData_PlayerOverallStatsData>, soloFreePlayOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData_PlayerOverallStatsData>, partyFreePlayOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData_PlayerOverallStatsData>, onlinePlayOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData_PlayerOverallStatsData>) = ".ctor";
            inst fn add_didUpdateCampaignOverallStatsDataEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MissionCompletionResults>, __il::Gc<crate::GlobalNamespace::IMissionNode>>>);
            inst fn add_didUpdatePartyFreePlayOverallStatsDataEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::LevelCompletionResults>, crate::GlobalNamespace::BeatmapDifficulty>>);
            inst fn add_didUpdateSoloFreePlayOverallStatsDataEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::LevelCompletionResults>, crate::GlobalNamespace::BeatmapDifficulty>>);
            inst fn get_allOverallStatsData() -> __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData_PlayerOverallStatsData>;
            inst fn get_campaignOverallStatsData() -> __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData_PlayerOverallStatsData>;
            inst fn get_onlinePlayOverallStatsData() -> __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData_PlayerOverallStatsData>;
            inst fn get_partyFreePlayOverallStatsData() -> __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData_PlayerOverallStatsData>;
            inst fn get_soloFreePlayOverallStatsData() -> __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData_PlayerOverallStatsData>;
            inst fn remove_didUpdateCampaignOverallStatsDataEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MissionCompletionResults>, __il::Gc<crate::GlobalNamespace::IMissionNode>>>);
            inst fn remove_didUpdatePartyFreePlayOverallStatsDataEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::LevelCompletionResults>, crate::GlobalNamespace::BeatmapDifficulty>>);
            inst fn remove_didUpdateSoloFreePlayOverallStatsDataEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::LevelCompletionResults>, crate::GlobalNamespace::BeatmapDifficulty>>);
        }
    }
}
#[cfg(feature = "cordl_class_PlayerAllOverallStatsData+PlayerOverallStatsData")]
cordl_type! {
    #[il2cpp("", "PlayerAllOverallStatsData/PlayerOverallStatsData", feature = "PlayerAllOverallStatsData+PlayerOverallStatsData")]
    class PlayerAllOverallStatsData_PlayerOverallStatsData: __il::Il2CppObject {
        fields {
            pub _goodCutsCount_k__BackingField: i32,
            pub _badCutsCount_k__BackingField: i32,
            pub _missedCutsCount_k__BackingField: i32,
            pub _totalScore_k__BackingField: i64,
            pub _playedLevelsCount_k__BackingField: i32,
            pub _clearedLevelsCount_k__BackingField: i32,
            pub _failedLevelsCount_k__BackingField: i32,
            pub _fullComboCount_k__BackingField: i32,
            pub _timePlayed_k__BackingField: f32,
            pub _handDistanceTravelled_k__BackingField: i32,
            pub _totalCutScore_k__BackingField: i64,
        }
        methods {
            ctor fn New_0();
            ctor fn New_i32_i32_i32_i64_i32_i32_i32_i32_f32_i32_i64_1(goodCutsCount: i32, badCutsCount: i32, missedCutsCount: i32, totalScore: i64, playedLevelsCount: i32, clearedLevelsCount: i32, failedLevelsCount: i32, fullComboCount: i32, timePlayed: f32, handDistanceTravelled: i32, totalCutScore: i64);
            inst fn UpdateWithLevelCompletionResults(levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_i32_i32_i64_i32_i32_i32_i32_f32_i32_i64_1(goodCutsCount: i32, badCutsCount: i32, missedCutsCount: i32, totalScore: i64, playedLevelsCount: i32, clearedLevelsCount: i32, failedLevelsCount: i32, fullComboCount: i32, timePlayed: f32, handDistanceTravelled: i32, totalCutScore: i64) = ".ctor";
            inst fn get_badCutsCount() -> i32;
            inst fn get_clearedLevelsCount() -> i32;
            inst fn get_failedLevelsCount() -> i32;
            inst fn get_fullComboCount() -> i32;
            inst fn get_goodCutsCount() -> i32;
            inst fn get_handDistanceTravelled() -> i32;
            inst fn get_missedCutsCount() -> i32;
            inst fn get_playedLevelsCount() -> i32;
            inst fn get_timePlayed() -> f32;
            inst fn get_totalCutScore() -> i64;
            inst fn get_totalScore() -> i64;
            static fn op_Addition(a: __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData_PlayerOverallStatsData>, b: __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData_PlayerOverallStatsData>) -> __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData_PlayerOverallStatsData>;
            inst fn set_badCutsCount(value: i32);
            inst fn set_clearedLevelsCount(value: i32);
            inst fn set_failedLevelsCount(value: i32);
            inst fn set_fullComboCount(value: i32);
            inst fn set_goodCutsCount(value: i32);
            inst fn set_handDistanceTravelled(value: i32);
            inst fn set_missedCutsCount(value: i32);
            inst fn set_playedLevelsCount(value: i32);
            inst fn set_timePlayed(value: f32);
            inst fn set_totalCutScore(value: i64);
            inst fn set_totalScore(value: i64);
        }
    }
}

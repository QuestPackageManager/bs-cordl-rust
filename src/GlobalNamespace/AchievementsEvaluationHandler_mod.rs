use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AchievementsEvaluationHandler")]
cordl_type! {
    #[il2cpp("", "AchievementsEvaluationHandler", feature = "AchievementsEvaluationHandler")]
    class AchievementsEvaluationHandler: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _clearedLevel100Achievement: __il::Gc<crate::GlobalNamespace::AchievementSO>,
            pub _totalScore100MillionAchievement: __il::Gc<crate::GlobalNamespace::AchievementSO>,
            pub _24HoursPlayedAchievement: __il::Gc<crate::GlobalNamespace::AchievementSO>,
            pub _kilometersTravelled100Achievement: __il::Gc<crate::GlobalNamespace::AchievementSO>,
            pub _15ExpertLevelsRankSAchievement: __il::Gc<crate::GlobalNamespace::AchievementSO>,
            pub _15ExpertLevelsFullComboAchievement: __il::Gc<crate::GlobalNamespace::AchievementSO>,
            pub _15HardLevelsRankSAchievement: __il::Gc<crate::GlobalNamespace::AchievementSO>,
            pub _15HardLevelsFullComboAchievement: __il::Gc<crate::GlobalNamespace::AchievementSO>,
            pub _expertLevelClearedWithoutModifiersAchievement: __il::Gc<crate::GlobalNamespace::AchievementSO>,
            pub _fullComboExpertWithoutModifiersAchievement: __il::Gc<crate::GlobalNamespace::AchievementSO>,
            pub _goodCuts10000Achievement: __il::Gc<crate::GlobalNamespace::AchievementSO>,
            pub _resultMinRankANormalWithoutModifiersAchievement: __il::Gc<crate::GlobalNamespace::AchievementSO>,
            pub _resultMinRankSHardWithoutModifiersAchievement: __il::Gc<crate::GlobalNamespace::AchievementSO>,
            pub _resultMinRankSSExpertWithoutModifiersAchievement: __il::Gc<crate::GlobalNamespace::AchievementSO>,
            pub _combo50NormalWithoutModifiersAchievement: __il::Gc<crate::GlobalNamespace::AchievementSO>,
            pub _combo100HardWithoutModifiersAchievement: __il::Gc<crate::GlobalNamespace::AchievementSO>,
            pub _combo500ExpertWithoutModifiersAchievement: __il::Gc<crate::GlobalNamespace::AchievementSO>,
            pub _clearedLevelWithoutModifiersAchievement: __il::Gc<crate::GlobalNamespace::AchievementSO>,
            pub _clearedLevelWithSongSpeedFasterModifierAchievement: __il::Gc<crate::GlobalNamespace::AchievementSO>,
            pub _clearedLevelWithInstaFailModifierAchievement: __il::Gc<crate::GlobalNamespace::AchievementSO>,
            pub _clearedLevelWithDisappearingArrowsModifierAchievement: __il::Gc<crate::GlobalNamespace::AchievementSO>,
            pub _clearedLevelWithBatteryEnergyModifierAchievement: __il::Gc<crate::GlobalNamespace::AchievementSO>,
            pub _cleared30MissionsAchievement: __il::Gc<crate::GlobalNamespace::AchievementSO>,
            pub _finalMissionClearedAchievement: __il::Gc<crate::GlobalNamespace::AchievementSO>,
            pub _allMissionClearedAchievement: __il::Gc<crate::GlobalNamespace::AchievementSO>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _platform: __il::Gc<crate::OculusStudios::Platform::Core::IPlatform>,
            pub _missionNodesManager: __il::Gc<crate::GlobalNamespace::IMissionNodesManager>,
        }
        methods {
            inst fn HandleCampaignOverallStatsDataDidUpdate(missionCompletionResults: __il::Gc<crate::GlobalNamespace::MissionCompletionResults>, missionNode: __il::Gc<crate::GlobalNamespace::IMissionNode>);
            inst fn HandlePartyFreePlayOverallStatsDataDidUpdate(levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>, beatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty);
            inst fn HandleSoloFreePlayOverallStatsDataDidUpdate(levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>, beatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty);
            ctor fn New();
            inst fn OnDestroy();
            inst fn ProcessLevelFinishData(beatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty, levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>);
            inst fn ProcessMissionFinishData(missionNode: __il::Gc<crate::GlobalNamespace::IMissionNode>, missionCompletionResults: __il::Gc<crate::GlobalNamespace::MissionCompletionResults>);
            inst fn ProcessSoloFreePlayLevelFinishData(beatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty, levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>);
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}

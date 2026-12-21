use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LevelCompletionResults")]
cordl_type! {
    #[il2cpp("", "LevelCompletionResults", feature = "LevelCompletionResults")]
    class LevelCompletionResults: __il::Il2CppObject {
        implements {
            crate::LiteNetLib::Utils::INetImmutableSerializable,
            crate::LiteNetLib::Utils::INetImmutableSerializable_1<__il::Gc<crate::GlobalNamespace::LevelCompletionResults>>,
            crate::System::IComparable,
        }
        fields {
            pub gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>,
            pub modifiedScore: i32,
            pub multipliedScore: i32,
            pub rank: crate::GlobalNamespace::RankModel_Rank,
            pub fullCombo: bool,
            pub leftSaberMovementDistance: f32,
            pub rightSaberMovementDistance: f32,
            pub leftHandMovementDistance: f32,
            pub rightHandMovementDistance: f32,
            pub levelEndStateType: crate::GlobalNamespace::LevelCompletionResults_LevelEndStateType,
            pub levelEndAction: crate::GlobalNamespace::LevelCompletionResults_LevelEndAction,
            pub energy: f32,
            pub goodCutsCount: i32,
            pub badCutsCount: i32,
            pub missedCount: i32,
            pub notGoodCount: i32,
            pub okCount: i32,
            pub maxCutScore: i32,
            pub totalCutScore: i32,
            pub goodCutsCountForNotesWithFullScoreScoringType: i32,
            pub averageCenterDistanceCutScoreForNotesWithFullScoreScoringType: f32,
            pub averageCutScoreForNotesWithFullScoreScoringType: f32,
            pub maxCombo: i32,
            pub endSongTime: f32,
            pub invalidated: bool,
        }
        types {
            #[cfg(feature = "LevelCompletionResults+LevelEndAction")]
            pub LevelEndAction = crate::GlobalNamespace::LevelCompletionResults_LevelEndAction;
            #[cfg(feature = "LevelCompletionResults+LevelEndStateType")]
            pub LevelEndStateType = crate::GlobalNamespace::LevelCompletionResults_LevelEndStateType;
        }
        methods {
            inst fn CompareTo(obj: __il::Gc<__il::Il2CppObject>) -> i32;
            static fn CreateFromSerializedData(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>) -> __il::Gc<crate::GlobalNamespace::LevelCompletionResults>;
            inst fn LiteNetLib_Utils_INetImmutableSerializable_LevelCompletionResults__CreateFromSerializedData(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>) -> __il::Gc<crate::GlobalNamespace::LevelCompletionResults> = "LiteNetLib.Utils.INetImmutableSerializable<LevelCompletionResults>.CreateFromSerializedData";
            ctor fn New_0();
            ctor fn New_GameplayModifiers_i32_i32_RankModel_Rank__cordl_bool_f32_f32_f32_f32_LevelCompletionResults_LevelEndStateType_LevelCompletionResults_LevelEndAction_f32_i32_i32_i32_i32_i32_i32_i32_i32_f32_f32_i32_f32__cordl_bool1(gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, modifiedScore: i32, multipliedScore: i32, rank: crate::GlobalNamespace::RankModel_Rank, fullCombo: bool, leftSaberMovementDistance: f32, rightSaberMovementDistance: f32, leftHandMovementDistance: f32, rightHandMovementDistance: f32, levelEndStateType: crate::GlobalNamespace::LevelCompletionResults_LevelEndStateType, levelEndAction: crate::GlobalNamespace::LevelCompletionResults_LevelEndAction, energy: f32, goodCutsCount: i32, badCutsCount: i32, missedCount: i32, notGoodCount: i32, okCount: i32, maxCutScore: i32, totalCutScore: i32, goodCutsCountForNotesWithFullScoreScoringType: i32, averageCenterDistanceCutScoreForNotesWithFullScoreScoringType: f32, averageCutScoreForNotesWithFullScoreScoringType: f32, maxCombo: i32, endSongTime: f32, invalidated: bool);
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_GameplayModifiers_i32_i32_RankModel_Rank__cordl_bool_f32_f32_f32_f32_LevelCompletionResults_LevelEndStateType_LevelCompletionResults_LevelEndAction_f32_i32_i32_i32_i32_i32_i32_i32_i32_f32_f32_i32_f32__cordl_bool1(gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>, modifiedScore: i32, multipliedScore: i32, rank: crate::GlobalNamespace::RankModel_Rank, fullCombo: bool, leftSaberMovementDistance: f32, rightSaberMovementDistance: f32, leftHandMovementDistance: f32, rightHandMovementDistance: f32, levelEndStateType: crate::GlobalNamespace::LevelCompletionResults_LevelEndStateType, levelEndAction: crate::GlobalNamespace::LevelCompletionResults_LevelEndAction, energy: f32, goodCutsCount: i32, badCutsCount: i32, missedCount: i32, notGoodCount: i32, okCount: i32, maxCutScore: i32, totalCutScore: i32, goodCutsCountForNotesWithFullScoreScoringType: i32, averageCenterDistanceCutScoreForNotesWithFullScoreScoringType: f32, averageCutScoreForNotesWithFullScoreScoringType: f32, maxCombo: i32, endSongTime: f32, invalidated: bool) = ".ctor";
            inst fn get_cumulativeScore() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_LevelCompletionResults+LevelEndAction")]
cordl_type! {
    #[il2cpp("", "LevelCompletionResults/LevelEndAction")]
    enum LevelCompletionResults_LevelEndAction: i32 {
        None = 0i32,
        Quit = 1i32,
        Restart = 2i32,
    }
}
#[cfg(feature = "cordl_class_LevelCompletionResults+LevelEndStateType")]
cordl_type! {
    #[il2cpp("", "LevelCompletionResults/LevelEndStateType")]
    enum LevelCompletionResults_LevelEndStateType: i32 {
        Cleared = 1i32,
        Failed = 2i32,
        Incomplete = 0i32,
    }
}

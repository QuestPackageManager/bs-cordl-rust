use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LevelCompletionResultsBase")]
cordl_type! {
    #[il2cpp("", "LevelCompletionResultsBase", feature = "LevelCompletionResultsBase")]
    class LevelCompletionResultsBase: __il::Il2CppObject, contract = LevelCompletionResultsBase_Methods {
        fields {
            pub levelEndStateType: crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndStateType,
            pub levelEndAction: crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndAction,
            pub startSongTime: f32,
            pub endSongTime: f32,
            pub energy: f32,
            pub gameplayModifierMask: i32,
            pub rank: crate::GlobalNamespace::RankModel_Rank,
            pub fullCombo: bool,
            pub score: crate::GlobalNamespace::LevelScore,
            pub maxCombo: i32,
            pub goodCutsCount: i32,
            pub badCutsCount: i32,
            pub missedCutsCount: i32,
            pub bombCutsCount: i32,
            pub obstacleHitsCount: i32,
        }
        types {
            #[cfg(feature = "LevelCompletionResultsBase+LevelEndAction")]
            pub LevelEndAction = crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndAction;
            #[cfg(feature = "LevelCompletionResultsBase+LevelEndStateType")]
            pub LevelEndStateType = crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndStateType;
        }
        methods {
            ctor fn New_0();
            ctor fn New_LevelCompletionResultsBase_LevelEndStateType_LevelCompletionResultsBase_LevelEndAction_f32_f32_f32_i32_RankModel_Rank__cordl_bool_LevelScore_i32_i32_i32_i32_i32_i32_1(levelEndStateType: crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndStateType, levelEndAction: crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndAction, startSongTime: f32, endSongTime: f32, energy: f32, gameplayModifierMask: i32, rank: crate::GlobalNamespace::RankModel_Rank, fullCombo: bool, score: crate::GlobalNamespace::LevelScore, maxCombo: i32, goodCutsCount: i32, badCutsCount: i32, missedCutsCount: i32, bombCutsCount: i32, obstacleHitsCount: i32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_LevelCompletionResultsBase_LevelEndStateType_LevelCompletionResultsBase_LevelEndAction_f32_f32_f32_i32_RankModel_Rank__cordl_bool_LevelScore_i32_i32_i32_i32_i32_i32_1(levelEndStateType: crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndStateType, levelEndAction: crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndAction, startSongTime: f32, endSongTime: f32, energy: f32, gameplayModifierMask: i32, rank: crate::GlobalNamespace::RankModel_Rank, fullCombo: bool, score: crate::GlobalNamespace::LevelScore, maxCombo: i32, goodCutsCount: i32, badCutsCount: i32, missedCutsCount: i32, bombCutsCount: i32, obstacleHitsCount: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LevelCompletionResultsBase+LevelEndAction")]
cordl_type! {
    #[il2cpp("", "LevelCompletionResultsBase/LevelEndAction")]
    enum LevelCompletionResultsBase_LevelEndAction: i32 {
        None = 0i32,
        Quit = 1i32,
        Restart = 2i32,
    }
}
#[cfg(feature = "cordl_class_LevelCompletionResultsBase+LevelEndStateType")]
cordl_type! {
    #[il2cpp("", "LevelCompletionResultsBase/LevelEndStateType")]
    enum LevelCompletionResultsBase_LevelEndStateType: i32 {
        Cleared = 1i32,
        Failed = 2i32,
        Incomplete = 0i32,
    }
}

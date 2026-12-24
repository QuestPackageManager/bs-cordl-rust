use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PrepareLevelCompletionResults")]
cordl_type! {
    #[il2cpp("", "PrepareLevelCompletionResults", feature = "PrepareLevelCompletionResults")]
    class PrepareLevelCompletionResults: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _gameplayModifiersModelSO: __il::Gc<crate::GlobalNamespace::GameplayModifiersModelSO>,
            pub _saberActivityCounter: __il::Gc<crate::GlobalNamespace::SaberActivityCounter>,
            pub _beatmapObjectExecutionRatingsRecorder: __il::Gc<crate::GlobalNamespace::BeatmapObjectExecutionRatingsRecorder>,
            pub _scoreController: __il::Gc<crate::GlobalNamespace::IScoreController>,
            pub _gameEnergyCounter: __il::Gc<crate::GlobalNamespace::GameEnergyCounter>,
            pub _beatmapData: __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>,
            pub _audioTimeSyncController: __il::Gc<crate::GlobalNamespace::AudioTimeSyncController>,
            pub _gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>,
            pub _comboController: __il::Gc<crate::GlobalNamespace::ComboController>,
        }
        methods {
            inst fn FillLevelCompletionResults(levelEndStateType: crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndStateType, levelEndAction: crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndAction) -> __il::Gc<crate::GlobalNamespace::LevelCompletionResults>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}

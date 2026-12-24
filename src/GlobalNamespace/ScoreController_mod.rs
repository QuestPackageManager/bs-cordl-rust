use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ScoreController")]
cordl_type! {
    #[il2cpp("", "ScoreController", feature = "ScoreController")]
    class ScoreController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IScoreController,
        }
        fields {
            pub _gameplayModifiersModel: __il::Gc<crate::GlobalNamespace::GameplayModifiersModelSO>,
            pub _gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>,
            pub _gameEnergyCounter: __il::Gc<crate::GlobalNamespace::IGameEnergyCounter>,
            pub _beatmapObjectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>,
            pub _audioTimeSyncController: __il::Gc<crate::GlobalNamespace::AudioTimeSyncController>,
            pub _recPlayState: __il::Gc<crate::BeatSaber::Automation::RecPlayBehaviourState>,
            pub _goodCutScoringElementPool: __il::Gc<crate::GlobalNamespace::GoodCutScoringElement_Pool>,
            pub _badCutScoringElementPool: __il::Gc<crate::GlobalNamespace::BadCutScoringElement_Pool>,
            pub _missScoringElementPool: __il::Gc<crate::GlobalNamespace::MissScoringElement_Pool>,
            pub _playerHeadAndObstacleInteraction: __il::Gc<crate::GlobalNamespace::PlayerHeadAndObstacleInteraction>,
            pub _blockLevelGameplayAnalyticsEventsCache: __il::Gc<crate::GlobalNamespace::IBlockLevelGameplayAnalyticsEventsCache>,
            pub scoreDidChangeEvent: __il::Gc<crate::System::Action_2<i32, i32>>,
            pub multiplierDidChangeEvent: __il::Gc<crate::System::Action_2<i32, f32>>,
            pub scoringForNoteStartedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ScoringElement>>>,
            pub scoringForNoteFinishedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ScoringElement>>>,
            pub _gameplayModifierParams: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>>>,
            pub _modifiedScore: i32,
            pub _immediateMaxPossibleModifiedScore: i32,
            pub _prevMultiplierFromModifiers: f32,
            pub _multipliedScore: i32,
            pub _immediateMaxPossibleMultipliedScore: i32,
            pub _invalidated: bool,
            pub _maxScoreMultiplierCounter: __il::Gc<crate::GlobalNamespace::ScoreMultiplierCounter>,
            pub _scoreMultiplierCounter: __il::Gc<crate::GlobalNamespace::ScoreMultiplierCounter>,
            pub _sortedNoteTimesWithoutScoringElements: __il::Gc<crate::System::Collections::Generic::List_1<f32>>,
            pub _sortedScoringElementsWithoutMultiplier: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::ScoringElement>>>,
            pub _scoringElementsWithMultiplier: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::ScoringElement>>>,
            pub _scoringElementsToRemove: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::ScoringElement>>>,
            pub _scoringElementsToDespawnNextFrame: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::ScoringElement>>>,
        }
        types {
            #[cfg(feature = "ScoreController+ApproximateFloatComparer")]
            pub ApproximateFloatComparer = crate::GlobalNamespace::ScoreController_ApproximateFloatComparer;
        }
        methods {
            inst fn DespawnScoringElement(scoringElement: __il::Gc<crate::GlobalNamespace::ScoringElement>);
            inst fn HandleNoteWasCut(noteController: __il::Gc<crate::GlobalNamespace::NoteController>, noteCutInfo: __il::ByRef<crate::GlobalNamespace::NoteCutInfo>);
            inst fn HandleNoteWasMissed(noteController: __il::Gc<crate::GlobalNamespace::NoteController>);
            inst fn HandleNoteWasSpawned(noteController: __il::Gc<crate::GlobalNamespace::NoteController>);
            inst fn HandlePlayerHeadDidEnterObstacles();
            inst fn HasMultipleNotesOnBeat(noteTime: f32) -> bool;
            inst fn LateUpdate();
            ctor fn New();
            inst fn OnDestroy();
            inst fn SetEnabled(enabled: bool);
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn add_multiplierDidChangeEvent(value: __il::Gc<crate::System::Action_2<i32, f32>>);
            inst fn add_scoreDidChangeEvent(value: __il::Gc<crate::System::Action_2<i32, i32>>);
            inst fn add_scoringForNoteFinishedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ScoringElement>>>);
            inst fn add_scoringForNoteStartedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ScoringElement>>>);
            inst fn get_immediateMaxPossibleModifiedScore() -> i32;
            inst fn get_immediateMaxPossibleMultipliedScore() -> i32;
            inst fn get_invalidated() -> bool;
            inst fn get_modifiedScore() -> i32;
            inst fn get_multipliedScore() -> i32;
            inst fn remove_multiplierDidChangeEvent(value: __il::Gc<crate::System::Action_2<i32, f32>>);
            inst fn remove_scoreDidChangeEvent(value: __il::Gc<crate::System::Action_2<i32, i32>>);
            inst fn remove_scoringForNoteFinishedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ScoringElement>>>);
            inst fn remove_scoringForNoteStartedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ScoringElement>>>);
        }
    }
}
#[cfg(feature = "cordl_class_ScoreController+ApproximateFloatComparer")]
cordl_type! {
    #[il2cpp("", "ScoreController/ApproximateFloatComparer", feature = "ScoreController+ApproximateFloatComparer")]
    class ScoreController_ApproximateFloatComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IComparer_1<f32>,
        }
        methods {
            inst fn Compare(x: f32, y: f32) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}

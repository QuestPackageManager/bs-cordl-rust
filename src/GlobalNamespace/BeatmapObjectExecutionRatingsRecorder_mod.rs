use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapObjectExecutionRatingsRecorder")]
cordl_type! {
    #[il2cpp("", "BeatmapObjectExecutionRatingsRecorder", feature = "BeatmapObjectExecutionRatingsRecorder")]
    class BeatmapObjectExecutionRatingsRecorder: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _scoreController: __il::Gc<crate::GlobalNamespace::IScoreController>,
            pub _beatmapObjectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>,
            pub _playerHeadAndObstacleInteraction: __il::Gc<crate::GlobalNamespace::PlayerHeadAndObstacleInteraction>,
            pub _audioTimeSyncController: __il::Gc<crate::GlobalNamespace::AudioTimeSyncController>,
            pub _beatmapObjectExecutionRatings: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::BeatmapObjectExecutionRating>>>,
            pub _hitObstacles: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>,
        }
        methods {
            inst fn HandleObstacleDidPassAvoidedMark(obstacleController: __il::Gc<crate::GlobalNamespace::ObstacleController>);
            inst fn HandlePlayerHeadDidEnterObstacle(obstacleController: __il::Gc<crate::GlobalNamespace::ObstacleController>);
            inst fn HandleScoringForNoteDidFinish(scoringElement: __il::Gc<crate::GlobalNamespace::ScoringElement>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn get_beatmapObjectExecutionRatings() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::BeatmapObjectExecutionRating>>>;
        }
    }
}

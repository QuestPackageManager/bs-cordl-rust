use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapObjectsAvoidance")]
cordl_type! {
    #[il2cpp("", "BeatmapObjectsAvoidance", feature = "BeatmapObjectsAvoidance")]
    class BeatmapObjectsAvoidance: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _zOffset: f32,
            pub _yOffset: f32,
            pub _gravity: crate::UnityEngine::Vector2,
            pub _towardsPlayerWrapperTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _audioTimeSource: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>,
            pub _beatmapData: __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>,
            pub _beatmapObjectSpawnController: __il::Gc<crate::GlobalNamespace::BeatmapObjectSpawnController>,
            pub _variableMovementDataProvider: __il::Gc<crate::GlobalNamespace::IVariableMovementDataProvider>,
            pub _jumpOffsetYProvider: __il::Gc<crate::GlobalNamespace::IJumpOffsetYProvider>,
            pub _playerTransforms: __il::Gc<crate::GlobalNamespace::PlayerTransforms>,
            pub _avoidanceYOffsetEvaluatorProvider: __il::Gc<crate::GlobalNamespace::BeatmapObjectAvoidanceYOffsetEvaluator>,
            pub _pathEvaluator: __il::Gc<crate::GlobalNamespace::BeatmapObjectAvoidancePathEvaluator>,
            pub _tiltEvaluator: __il::Gc<crate::GlobalNamespace::BeatmapObjectAvoidanceTiltEvaluator>,
            pub _pathBezierSplineEvaluator: __il::Gc<crate::GlobalNamespace::BezierSplineEvaluator>,
            pub _accelerationBezierSplineEvaluator: __il::Gc<crate::GlobalNamespace::BezierSplineEvaluator>,
            pub _transform: __il::Gc<crate::UnityEngine::Transform>,
        }
        methods {
            inst fn AdjustPositionWithOffsetDirection(position: __il::ByRefMut<crate::UnityEngine::Vector2>, lineIndex: i32, offsetDirection: crate::GlobalNamespace::OffsetDirection);
            inst fn Awake();
            inst fn BuildAnimationCurvePath() -> bool;
            inst fn HandleBeatmapObjectSpawnControllerDidInit();
            ctor fn New();
            inst fn OnDestroy();
            inst fn SetupAndRun();
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}

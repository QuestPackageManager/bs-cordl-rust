use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapObjectAvoidancePathEvaluator")]
cordl_type! {
    #[il2cpp("", "BeatmapObjectAvoidancePathEvaluator", feature = "BeatmapObjectAvoidancePathEvaluator")]
    class BeatmapObjectAvoidancePathEvaluator: __il::Il2CppObject {
        fields {
            pub _jumpStartZ: f32,
            pub _jumpEndZ: f32,
            pub _zOffset: f32,
            pub _yOffset: f32,
            pub _noteJumpSpeed: f32,
            pub _moveToPlayerHeadTParam: f32,
            pub _pathBezierCurveEvaluator: __il::Gc<crate::GlobalNamespace::BezierSplineEvaluator>,
            pub _audioTimeSource: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>,
            pub _playerTransforms: __il::Gc<crate::GlobalNamespace::PlayerTransforms>,
        }
        methods {
            inst fn GetCurrentPathPosition() -> crate::UnityEngine::Vector3;
            ctor fn New(audioTimeSource: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>, playerTransforms: __il::Gc<crate::GlobalNamespace::PlayerTransforms>, pathBezierCurveEvaluator: __il::Gc<crate::GlobalNamespace::BezierSplineEvaluator>, jumpStartZ: f32, jumpEndZ: f32, yOffset: f32, zOffset: f32, noteJumpSeed: f32, moveToPlayerHeadTParam: f32);
            inst fn _ctor(audioTimeSource: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>, playerTransforms: __il::Gc<crate::GlobalNamespace::PlayerTransforms>, pathBezierCurveEvaluator: __il::Gc<crate::GlobalNamespace::BezierSplineEvaluator>, jumpStartZ: f32, jumpEndZ: f32, yOffset: f32, zOffset: f32, noteJumpSeed: f32, moveToPlayerHeadTParam: f32) = ".ctor";
        }
    }
}

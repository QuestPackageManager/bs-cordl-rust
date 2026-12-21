use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapObjectAvoidanceTiltEvaluator")]
cordl_type! {
    #[il2cpp("", "BeatmapObjectAvoidanceTiltEvaluator", feature = "BeatmapObjectAvoidanceTiltEvaluator")]
    class BeatmapObjectAvoidanceTiltEvaluator: __il::Il2CppObject {
        fields {
            pub _audioTimeSource: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>,
            pub _gravity: crate::UnityEngine::Vector2,
            pub _normalizedGravity: crate::UnityEngine::Vector2,
            pub _bezierSplineEvaluator: __il::Gc<crate::GlobalNamespace::BezierSplineEvaluator>,
            pub _currentAcceleration: f32,
        }
        consts {
            kLookAheadTime: f32 = 0.2f32;
        }
        methods {
            inst fn GetTiltAngle() -> f32;
            ctor fn New(audioTimeSource: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>, bezierSplineEvaluator: __il::Gc<crate::GlobalNamespace::BezierSplineEvaluator>, gravity: crate::UnityEngine::Vector2);
            inst fn _ctor(audioTimeSource: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>, bezierSplineEvaluator: __il::Gc<crate::GlobalNamespace::BezierSplineEvaluator>, gravity: crate::UnityEngine::Vector2) = ".ctor";
        }
    }
}

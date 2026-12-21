use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PosePrediction")]
cordl_type! {
    #[il2cpp("", "PosePrediction", feature = "PosePrediction")]
    class PosePrediction: __il::Il2CppObject {
        methods {
            static fn InterpolatePose(prev: crate::UnityEngine::Pose, curr: crate::UnityEngine::Pose, t: f32) -> crate::UnityEngine::Pose;
            static fn InterpolatePoseSerializable(a: crate::GlobalNamespace::PoseSerializable, b: crate::GlobalNamespace::PoseSerializable, t: f32) -> crate::GlobalNamespace::PoseSerializable;
            ctor fn New();
            static fn PredictPose(prev: crate::UnityEngine::Pose, prevTime: i64, curr: crate::UnityEngine::Pose, currTime: i64, _cordl_time: i64) -> crate::UnityEngine::Pose;
            static fn PredictPoseSerializable(prev: crate::GlobalNamespace::PoseSerializable, prevTime: i64, curr: crate::GlobalNamespace::PoseSerializable, currTime: i64, _cordl_time: i64) -> crate::GlobalNamespace::PoseSerializable;
            inst fn _ctor() = ".ctor";
        }
    }
}

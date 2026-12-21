use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+RecPlay+PoseSampler")]
cordl_type! {
    #[il2cpp("BeatSaber.RecPlay", "PoseSampler", feature = "BeatSaber+RecPlay+PoseSampler")]
    class PoseSampler: __il::Il2CppObject {
        methods {
            static fn FindPoseSample(frames: __il::Gc<__il::Il2CppArray<crate::BeatSaber::RecPlay::PoseFrame>>, _cordl_time: f32, nearest: i32) -> crate::BeatSaber::RecPlay::FrameSample;
            static fn InterpolatePoseSample(frames: __il::Gc<__il::Il2CppArray<crate::BeatSaber::RecPlay::PoseFrame>>, sample: __il::ByRef<crate::BeatSaber::RecPlay::FrameSample>) -> crate::UnityEngine::Pose;
            static fn SamplePose(frames: __il::Gc<__il::Il2CppArray<crate::BeatSaber::RecPlay::PoseFrame>>, _cordl_time: f32, nearest: __il::ByRefMut<i32>) -> crate::UnityEngine::Pose;
        }
    }
}

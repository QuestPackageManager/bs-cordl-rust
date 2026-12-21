use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+RecPlay+Poser")]
cordl_type! {
    #[il2cpp("BeatSaber.RecPlay", "Poser", feature = "BeatSaber+RecPlay+Poser")]
    class Poser: __il::Il2CppObject {
        methods {
            static fn InterpolatePose(a: __il::ByRef<crate::UnityEngine::Pose>, b: __il::ByRef<crate::UnityEngine::Pose>, t: f32) -> crate::UnityEngine::Pose;
            static fn InvertPose(pose: crate::UnityEngine::Pose) -> crate::UnityEngine::Pose;
            static fn MirrorPoseYZ(pose: crate::UnityEngine::Pose) -> crate::UnityEngine::Pose;
        }
    }
}

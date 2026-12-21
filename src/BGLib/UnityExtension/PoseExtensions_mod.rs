use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+UnityExtension+PoseExtensions")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension", "PoseExtensions", feature = "BGLib+UnityExtension+PoseExtensions")]
    class PoseExtensions: __il::Il2CppObject {
        methods {
            static fn InterpolateTo(a: crate::UnityEngine::Pose, b: crate::UnityEngine::Pose, t: f32) -> crate::UnityEngine::Pose;
            static fn Invert(pose: crate::UnityEngine::Pose) -> crate::UnityEngine::Pose;
            static fn LerpTo(a: crate::UnityEngine::Pose, b: crate::UnityEngine::Pose, t: f32) -> crate::UnityEngine::Pose;
            static fn MirrorController(pose: crate::UnityEngine::Pose) -> crate::UnityEngine::Pose;
        }
    }
}

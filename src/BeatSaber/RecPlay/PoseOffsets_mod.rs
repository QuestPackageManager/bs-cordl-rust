use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+RecPlay+PoseOffsets")]
cordl_type! {
    #[il2cpp("BeatSaber.RecPlay", "PoseOffsets", feature = "BeatSaber+RecPlay+PoseOffsets")]
    struct PoseOffsets {
        fields {
            pub room: crate::UnityEngine::Pose,
            pub leftController: crate::UnityEngine::Pose,
            pub rightController: crate::UnityEngine::Pose,
        }
        methods {
            inst fn Adjust(pose: __il::ByRefMut<crate::BeatSaber::RecPlay::PlayerPose>);
        }
    }
}

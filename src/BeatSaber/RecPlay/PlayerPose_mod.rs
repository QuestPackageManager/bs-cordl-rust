use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+RecPlay+PlayerPose")]
cordl_type! {
    #[il2cpp("BeatSaber.RecPlay", "PlayerPose", feature = "BeatSaber+RecPlay+PlayerPose")]
    struct PlayerPose {
        fields {
            pub head: crate::UnityEngine::Pose,
            pub leftHand: crate::UnityEngine::Pose,
            pub rightHand: crate::UnityEngine::Pose,
        }
    }
}

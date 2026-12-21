use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+RecPlay+PlayerPoseFrame")]
cordl_type! {
    #[il2cpp("BeatSaber.RecPlay", "PlayerPoseFrame", feature = "BeatSaber+RecPlay+PlayerPoseFrame")]
    struct PlayerPoseFrame {
        fields {
            pub _cordl_time: f32,
            pub pose: crate::BeatSaber::RecPlay::PlayerPose,
        }
    }
}

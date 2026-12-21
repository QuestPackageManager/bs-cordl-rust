use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+RecPlay+PoseFrame")]
cordl_type! {
    #[il2cpp("BeatSaber.RecPlay", "PoseFrame", feature = "BeatSaber+RecPlay+PoseFrame")]
    struct PoseFrame {
        fields {
            pub _cordl_time: f32,
            pub pose: crate::UnityEngine::Pose,
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+RecPlay+PoseNoise")]
cordl_type! {
    #[il2cpp("BeatSaber.RecPlay", "PoseNoise", feature = "BeatSaber+RecPlay+PoseNoise")]
    struct PoseNoise {
        fields {
            pub frequency: f32,
            pub _cordl_move: f32,
            pub rotate: f32,
        }
        methods {
            inst fn Sample(_cordl_time: f32) -> crate::UnityEngine::Pose;
            static fn SampleLemniscateOfBernoulli(_cordl_time: f32) -> crate::UnityEngine::Vector2;
        }
    }
}

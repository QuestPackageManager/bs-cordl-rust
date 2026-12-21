use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+RecPlay+PlayerPoseSampler")]
cordl_type! {
    #[il2cpp("BeatSaber.RecPlay", "PlayerPoseSampler", feature = "BeatSaber+RecPlay+PlayerPoseSampler")]
    class PlayerPoseSampler: __il::Il2CppObject {
        fields {
            pub offsets: crate::BeatSaber::RecPlay::PoseOffsets,
            pub frames: crate::BeatSaber::RecPlay::PlayerPoseFrames,
            pub _headNearestFrame: i32,
            pub _leftHandNearestFrame: i32,
            pub _rightHandNearestFrame: i32,
        }
        methods {
            ctor fn New();
            inst fn Sample(_cordl_time: f32, player: __il::ByRefMut<crate::BeatSaber::RecPlay::PlayerPose>);
            inst fn _ctor() = ".ctor";
        }
    }
}

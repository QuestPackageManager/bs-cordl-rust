use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+RecPlay+PlayerPoseCapturer")]
cordl_type! {
    #[il2cpp("BeatSaber.RecPlay", "PlayerPoseCapturer", feature = "BeatSaber+RecPlay+PlayerPoseCapturer")]
    class PlayerPoseCapturer: __il::Il2CppObject {
        fields {
            pub frames: __il::Gc<crate::System::Collections::Generic::List_1<crate::BeatSaber::RecPlay::PlayerPoseFrame>>,
        }
        methods {
            inst fn Capture(_cordl_time: f32, pose: crate::BeatSaber::RecPlay::PlayerPose);
            inst fn CreatePlayerPoseFrames() -> crate::BeatSaber::RecPlay::PlayerPoseFrames;
            ctor fn New(capacity: i32);
            inst fn _ctor(capacity: i32) = ".ctor";
        }
    }
}

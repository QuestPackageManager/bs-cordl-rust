use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+RecPlay+PlayerPoseFrames")]
cordl_type! {
    #[il2cpp("BeatSaber.RecPlay", "PlayerPoseFrames", feature = "BeatSaber+RecPlay+PlayerPoseFrames")]
    struct PlayerPoseFrames {
        fields {
            pub head: __il::Gc<__il::Il2CppArray<crate::BeatSaber::RecPlay::PoseFrame>>,
            pub leftHand: __il::Gc<__il::Il2CppArray<crate::BeatSaber::RecPlay::PoseFrame>>,
            pub rightHand: __il::Gc<__il::Il2CppArray<crate::BeatSaber::RecPlay::PoseFrame>>,
        }
    }
}

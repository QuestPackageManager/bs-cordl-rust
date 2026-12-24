use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+IAvatarPoseDataProvider")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "IAvatarPoseDataProvider", feature = "BeatSaber+AvatarCore+IAvatarPoseDataProvider")]
    interface IAvatarPoseDataProvider, contract = IAvatarPoseDataProvider_Methods {
        methods {
            virtual(1) fn add_poseDidChangeEvent(value: __il::Gc<crate::System::Action_1<crate::BeatSaber::AvatarCore::AvatarPoseData>>);
            virtual(0) fn get_currentPose() -> crate::BeatSaber::AvatarCore::AvatarPoseData;
            virtual(2) fn remove_poseDidChangeEvent(value: __il::Gc<crate::System::Action_1<crate::BeatSaber::AvatarCore::AvatarPoseData>>);
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+BeatAvatarAdapter+BeatAvatar")]
cordl_type! {
    #[il2cpp("BeatSaber.BeatAvatarAdapter", "BeatAvatar", feature = "BeatSaber+BeatAvatarAdapter+BeatAvatar")]
    class BeatAvatar: crate::BeatSaber::AvatarCore::Avatar, marker = UnityObject {
        fields {
            pub _avatarVisualController: __il::Gc<crate::BeatSaber::BeatAvatarSDK::BeatAvatarVisualController>,
            pub _avatarPoseController: __il::Gc<crate::BeatSaber::BeatAvatarSDK::BeatAvatarPoseController>,
        }
        methods {
            ctor fn New();
            virtual(5) fn SetLightColor(lightColor: crate::UnityEngine::Color);
            virtual(8) fn UpdateAvatarFromOptionalData(data: crate::BeatSaber::AvatarCore::OptionalAvatarData, playbackDelayMs: i64);
            virtual(6) fn UpdateAvatarFromPose(currentPose: crate::BeatSaber::AvatarCore::AvatarPoseData);
            virtual(7) fn UpdateAvatarFromVisualData(visualData: crate::GlobalNamespace::MultiplayerAvatarsData);
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_bodyCenterWorldPosition() -> crate::UnityEngine::Vector3;
        }
    }
}

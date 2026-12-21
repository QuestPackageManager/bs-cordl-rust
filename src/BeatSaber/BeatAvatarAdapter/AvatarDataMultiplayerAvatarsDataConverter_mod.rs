use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_BeatSaber+BeatAvatarAdapter+AvatarDataMultiplayerAvatarsDataConverter"
)]
cordl_type! {
    #[il2cpp("BeatSaber.BeatAvatarAdapter", "AvatarDataMultiplayerAvatarsDataConverter", feature = "BeatSaber+BeatAvatarAdapter+AvatarDataMultiplayerAvatarsDataConverter")]
    class AvatarDataMultiplayerAvatarsDataConverter: __il::Il2CppObject {
        methods {
            static fn CreateAvatarData(multiplayerAvatarsData: crate::GlobalNamespace::MultiplayerAvatarData) -> __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarData>;
            static fn CreateMultiplayerAvatarsData(avatarData: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarData>) -> crate::GlobalNamespace::MultiplayerAvatarData;
        }
    }
}

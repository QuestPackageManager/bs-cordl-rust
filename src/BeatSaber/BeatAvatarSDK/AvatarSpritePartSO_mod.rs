use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+BeatAvatarSDK+AvatarSpritePartSO")]
cordl_type! {
    #[il2cpp("BeatSaber.BeatAvatarSDK", "AvatarSpritePartSO", feature = "BeatSaber+BeatAvatarSDK+AvatarSpritePartSO")]
    class AvatarSpritePartSO: crate::BeatSaber::BeatAvatarSDK::AvatarPartSO_1<__il::Gc<crate::UnityEngine::Sprite>>, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_sprite() -> __il::Gc<crate::UnityEngine::Sprite>;
        }
    }
}

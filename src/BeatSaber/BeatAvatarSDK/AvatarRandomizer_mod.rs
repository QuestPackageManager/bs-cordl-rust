use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+BeatAvatarSDK+AvatarRandomizer")]
cordl_type! {
    #[il2cpp("BeatSaber.BeatAvatarSDK", "AvatarRandomizer", feature = "BeatSaber+BeatAvatarSDK+AvatarRandomizer")]
    class AvatarRandomizer: __il::Il2CppObject {
        methods {
            static fn RandomizeAll(avatarData: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarData>, avatarPartsModel: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarPartsModel>);
            static fn RandomizeColors(avatarData: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarData>);
            static fn RandomizeModels(avatarData: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarData>, avatarPartsModel: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarPartsModel>);
        }
    }
}

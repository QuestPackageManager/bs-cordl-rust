use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+BeatAvatarAdapter+AvatarEditor+EditAvatarHistorySnapshot")]
cordl_type! {
    #[il2cpp("BeatSaber.BeatAvatarAdapter.AvatarEditor", "EditAvatarHistorySnapshot", feature = "BeatSaber+BeatAvatarAdapter+AvatarEditor+EditAvatarHistorySnapshot")]
    struct EditAvatarHistorySnapshot {
        fields {
            pub avatarEditPart: crate::BeatSaber::BeatAvatarSDK::AvatarPart,
            pub avatarData: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarData>,
        }
        methods {
            inst fn _ctor(avatarData: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarData>, avatarEditPart: crate::BeatSaber::BeatAvatarSDK::AvatarPart) = ".ctor";
        }
    }
}

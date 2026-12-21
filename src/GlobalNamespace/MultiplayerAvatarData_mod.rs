use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerAvatarData")]
cordl_type! {
    #[il2cpp("", "MultiplayerAvatarData", feature = "MultiplayerAvatarData")]
    struct MultiplayerAvatarData {
        fields {
            pub avatarTypeIdentifierHash: u32,
            pub data: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn _ctor(avatarTypeIdentifierHash: u32, data: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+OptionalAvatarData")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "OptionalAvatarData", feature = "BeatSaber+AvatarCore+OptionalAvatarData")]
    struct OptionalAvatarData {
        implements {
            crate::System::IEquatable_1<crate::BeatSaber::AvatarCore::OptionalAvatarData>,
        }
        fields {
            pub dataType: u32,
            pub length: i32,
            pub data: __il::Gc<__il::Il2CppArray<u8>>,
        }
        consts {
            kMaxDataSize: i32 = 2048i32;
        }
        methods {
            inst fn Equals(other: crate::BeatSaber::AvatarCore::OptionalAvatarData) -> bool;
        }
    }
}

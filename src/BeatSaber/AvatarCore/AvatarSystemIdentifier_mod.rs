use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+AvatarSystemIdentifier")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "AvatarSystemIdentifier", feature = "BeatSaber+AvatarCore+AvatarSystemIdentifier")]
    struct AvatarSystemIdentifier {
        implements {
            crate::System::IEquatable_1<crate::BeatSaber::AvatarCore::AvatarSystemIdentifier>,
        }
        fields {
            pub value: __il::Gc<__il::Il2CppString>,
            pub hash: u32,
        }
        methods {
            inst fn Equals_AvatarSystemIdentifier0(other: crate::BeatSaber::AvatarCore::AvatarSystemIdentifier) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn HashAvatarSystemTypeMultiplier(avatarSystemTypeIdentifier: __il::Gc<__il::Il2CppString>) -> u32;
            inst fn _ctor(avatarSystemTypeIdentifier: __il::Gc<__il::Il2CppString>) = ".ctor";
            static fn op_Equality(obj1: crate::BeatSaber::AvatarCore::AvatarSystemIdentifier, obj2: crate::BeatSaber::AvatarCore::AvatarSystemIdentifier) -> bool;
            static fn op_Inequality(obj1: crate::BeatSaber::AvatarCore::AvatarSystemIdentifier, obj2: crate::BeatSaber::AvatarCore::AvatarSystemIdentifier) -> bool;
        }
    }
}

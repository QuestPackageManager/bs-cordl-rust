use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AuthenticationToken")]
cordl_type! {
    #[il2cpp("", "AuthenticationToken", feature = "AuthenticationToken")]
    struct AuthenticationToken {
        implements {
            crate::LiteNetLib::Utils::INetImmutableSerializable,
            crate::LiteNetLib::Utils::INetImmutableSerializable_1<crate::GlobalNamespace::AuthenticationToken>,
        }
        fields {
            pub platform: crate::GlobalNamespace::AuthenticationToken_PlatformType,
            pub userId: __il::Gc<__il::Il2CppString>,
            pub userName: __il::Gc<__il::Il2CppString>,
            pub sessionToken: __il::Gc<__il::Il2CppString>,
        }
        types {
            #[cfg(feature = "AuthenticationToken+PlatformType")]
            pub PlatformType = crate::GlobalNamespace::AuthenticationToken_PlatformType;
        }
        methods {
            inst fn CreateFromSerializedData(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>) -> crate::GlobalNamespace::AuthenticationToken;
            static fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>) -> crate::GlobalNamespace::AuthenticationToken;
            static fn FromHex(str: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn FromUtf8(str: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GetHexVal(c: __il::Il2CppChar) -> u8;
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            static fn ToHex(bytes: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppString>;
            static fn ToUtf8(bytes: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(platform: crate::GlobalNamespace::AuthenticationToken_PlatformType, userId: __il::Gc<__il::Il2CppString>, userName: __il::Gc<__il::Il2CppString>, sessionToken: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_AuthenticationToken+PlatformType")]
cordl_type! {
    #[il2cpp("", "AuthenticationToken/PlatformType")]
    enum AuthenticationToken_PlatformType: u8 {
        Test = 0u8,
        OculusRift = 1u8,
        Oculus = 2u8,
        Steam = 3u8,
        PS4 = 4u8,
        PS4Dev = 5u8,
        PS4Cert = 6u8,
        PS5 = 7u8,
        PS5Dev = 8u8,
        PS5Cert = 9u8,
        ;
        OculusQuest = Oculus,
    }
}

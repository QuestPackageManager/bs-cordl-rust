use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+OptionalAvatarDataPacket")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "OptionalAvatarDataPacket", feature = "BeatSaber+AvatarCore+OptionalAvatarDataPacket")]
    class OptionalAvatarDataPacket: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IPoolablePacket,
            crate::LiteNetLib::Utils::INetSerializable,
        }
        fields {
            pub dataType: u32,
            pub data: __il::Gc<crate::GlobalNamespace::ByteArrayNetSerializable>,
        }
        methods {
            inst fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            inst fn Init_OptionalAvatarData0(optionalAvatarData: crate::BeatSaber::AvatarCore::OptionalAvatarData) -> __il::Gc<crate::BeatSaber::AvatarCore::OptionalAvatarDataPacket> = "Init";
            inst fn Init_u32_Il2CppArray_i32_1(dataType: u32, data: __il::Gc<__il::Il2CppArray<u8>>, length: i32) -> __il::Gc<crate::BeatSaber::AvatarCore::OptionalAvatarDataPacket> = "Init";
            ctor fn New();
            inst fn Release();
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor() = ".ctor";
            static fn get_pool() -> __il::Gc<crate::GlobalNamespace::PacketPool_1<__il::Gc<crate::BeatSaber::AvatarCore::OptionalAvatarDataPacket>>>;
        }
    }
}

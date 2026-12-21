use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+NetPacket")]
cordl_type! {
    #[il2cpp("LiteNetLib", "NetPacket", feature = "LiteNetLib+NetPacket")]
    class NetPacket: __il::Il2CppObject {
        fields {
            pub RawData: __il::Gc<__il::Il2CppArray<u8>>,
            pub Size: i32,
            pub UserData: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn FromBytes(data: __il::Gc<__il::Il2CppArray<u8>>, start: i32, packetSize: i32) -> bool;
            inst fn GetHeaderSize_1() -> i32 = "GetHeaderSize";
            static fn GetHeaderSize_PacketProperty0(property: crate::LiteNetLib::PacketProperty) -> i32 = "GetHeaderSize";
            inst fn MarkFragmented();
            ctor fn New_PacketProperty_i32_1(property: crate::LiteNetLib::PacketProperty, _cordl_size: i32);
            ctor fn New_i32_0(_cordl_size: i32);
            inst fn _ctor_PacketProperty_i32_1(property: crate::LiteNetLib::PacketProperty, _cordl_size: i32) = ".ctor";
            inst fn _ctor_i32_0(_cordl_size: i32) = ".ctor";
            inst fn get_ChannelId() -> u8;
            inst fn get_ConnectionNumber() -> u8;
            inst fn get_FragmentId() -> u16;
            inst fn get_FragmentPart() -> u16;
            inst fn get_FragmentsTotal() -> u16;
            inst fn get_IsFragmented() -> bool;
            inst fn get_Property() -> crate::LiteNetLib::PacketProperty;
            inst fn get_Sequence() -> u16;
            inst fn set_ChannelId(value: u8);
            inst fn set_ConnectionNumber(value: u8);
            inst fn set_FragmentId(value: u16);
            inst fn set_FragmentPart(value: u16);
            inst fn set_FragmentsTotal(value: u16);
            inst fn set_Property(value: crate::LiteNetLib::PacketProperty);
            inst fn set_Sequence(value: u16);
        }
    }
}

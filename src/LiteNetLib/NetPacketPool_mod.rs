use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+NetPacketPool")]
cordl_type! {
    #[il2cpp("LiteNetLib", "NetPacketPool", feature = "LiteNetLib+NetPacketPool")]
    class NetPacketPool: __il::Il2CppObject {
        fields {
            pub _pool: __il::Gc<__il::Il2CppArray<__il::Gc<crate::LiteNetLib::NetPacket>>>,
            pub _lock: __il::Gc<crate::System::Threading::ReaderWriterLockSlim>,
            pub _count: i32,
        }
        methods {
            inst fn GetPacket(_cordl_size: i32) -> __il::Gc<crate::LiteNetLib::NetPacket>;
            inst fn GetWithData(property: crate::LiteNetLib::PacketProperty, data: __il::Gc<__il::Il2CppArray<u8>>, start: i32, length: i32) -> __il::Gc<crate::LiteNetLib::NetPacket>;
            inst fn GetWithProperty_PacketProperty1(property: crate::LiteNetLib::PacketProperty) -> __il::Gc<crate::LiteNetLib::NetPacket> = "GetWithProperty";
            inst fn GetWithProperty_i32_0(property: crate::LiteNetLib::PacketProperty, _cordl_size: i32) -> __il::Gc<crate::LiteNetLib::NetPacket> = "GetWithProperty";
            ctor fn New();
            inst fn Recycle(packet: __il::Gc<crate::LiteNetLib::NetPacket>);
            inst fn _ctor() = ".ctor";
        }
    }
}

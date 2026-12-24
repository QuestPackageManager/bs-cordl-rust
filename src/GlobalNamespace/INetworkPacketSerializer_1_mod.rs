use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_INetworkPacketSerializer_1")]
cordl_type! {
    #[il2cpp("", "INetworkPacketSerializer`1", feature = "INetworkPacketSerializer_1")]
    interface INetworkPacketSerializer_1<TData>, contract = INetworkPacketSerializer_1_Methods {
        implements {
            crate::GlobalNamespace::INetworkPacketProcessor_1<TData>,
        }
        methods {
            virtual(0) fn ProcessAllPackets(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, data: TData);
            virtual(1) fn SerializePacket(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, packet: __il::Gc<crate::LiteNetLib::Utils::INetSerializable>);
        }
    }
}

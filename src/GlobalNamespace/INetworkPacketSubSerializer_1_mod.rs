use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_INetworkPacketSubSerializer_1")]
cordl_type! {
    #[il2cpp("", "INetworkPacketSubSerializer`1", feature = "INetworkPacketSubSerializer_1")]
    interface INetworkPacketSubSerializer_1<TData>, contract = INetworkPacketSubSerializer_1_Methods {
        implements {
            crate::GlobalNamespace::INetworkPacketProcessor_1<TData>,
        }
        methods {
            virtual(0) fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, length: i32, data: TData);
            virtual(2) fn HandlesType(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            virtual(1) fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, packet: __il::Gc<crate::LiteNetLib::Utils::INetSerializable>);
        }
    }
}

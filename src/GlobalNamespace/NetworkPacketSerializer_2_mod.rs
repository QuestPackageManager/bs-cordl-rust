use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NetworkPacketSerializer_2")]
cordl_type! {
    #[il2cpp("", "NetworkPacketSerializer`2", feature = "NetworkPacketSerializer_2")]
    class NetworkPacketSerializer_2<TType, TData>: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::INetworkPacketProcessor_1<TData>,
            crate::GlobalNamespace::INetworkPacketSerializer_1<TData>,
            crate::GlobalNamespace::INetworkPacketSubSerializer_1<TData>,
        }
        fields {
            pub _messsageHandlers: __il::Gc<crate::System::Collections::Generic::Dictionary_2<u8, __il::Gc<crate::System::Action_3<__il::Gc<crate::LiteNetLib::Utils::NetDataReader>, i32, TData>>>>,
            pub _typeRegistry: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Type>, u8>>,
            pub _subSerializerRegistry: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::GlobalNamespace::INetworkPacketSubSerializer_1<TData>>, u8>>,
            pub _packetTypeNames: __il::Gc<crate::System::Collections::Generic::Dictionary_2<u8, __il::Gc<__il::Il2CppString>>>,
            pub _subSerializerPacketTypes: __il::Gc<crate::System::Collections::Generic::HashSet_1<u8>>,
            pub _internalWriter: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>,
            pub _packetProcessedHandler: __il::Gc<crate::GlobalNamespace::INetworkPacketProcessedHandler_1<TData>>,
        }
        methods {
            inst fn CopyFrom(other: __il::Gc<crate::GlobalNamespace::NetworkPacketSerializer_2<TType, TData>>);
            inst fn HandlesType(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            inst fn INetworkPacketSubSerializer_TData__Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, length: i32, data: TData) = "INetworkPacketSubSerializer<TData>.Deserialize";
            inst fn INetworkPacketSubSerializer_TData__Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, packet: __il::Gc<crate::LiteNetLib::Utils::INetSerializable>) = "INetworkPacketSubSerializer<TData>.Serialize";
            inst fn Log(message: __il::Gc<__il::Il2CppString>);
            ctor fn New();
            inst fn ProcessAllPackets(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, data: TData);
            inst fn ProcessPacket(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, data: TData) -> bool;
            inst fn ProcessPacketInternal(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, length: i32, data: TData);
            inst fn RegisterCallback_Action_1_0<TPacket>(packetType: TType, callback: __il::Gc<crate::System::Action_1<TPacket>>) = "RegisterCallback";
            inst fn RegisterCallback_Action_1_Func_1_1<TPacket>(packetType: TType, callback: __il::Gc<crate::System::Action_1<TPacket>>, constructor: __il::Gc<crate::System::Func_1<TPacket>>) = "RegisterCallback";
            inst fn RegisterCallback_Action_2_2<TPacket>(packetType: TType, callback: __il::Gc<crate::System::Action_2<TPacket, TData>>) = "RegisterCallback";
            inst fn RegisterCallback_Action_2_Func_1_3<TPacket>(packetType: TType, callback: __il::Gc<crate::System::Action_2<TPacket, TData>>, constructor: __il::Gc<crate::System::Func_1<TPacket>>) = "RegisterCallback";
            inst fn RegisterCallback_Action_2_Func_2_4<TPacket>(packetType: TType, callback: __il::Gc<crate::System::Action_2<TPacket, TData>>, constructor: __il::Gc<crate::System::Func_2<TData, TPacket>>) = "RegisterCallback";
            inst fn RegisterSubSerializer(packetType: TType, subSubSerializer: __il::Gc<crate::GlobalNamespace::INetworkPacketSubSerializer_1<TData>>);
            inst fn SerializePacket(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, packet: __il::Gc<crate::LiteNetLib::Utils::INetSerializable>);
            inst fn SerializePacketInternal(externalWriter: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, packet: __il::Gc<crate::LiteNetLib::Utils::INetSerializable>, prependLength: bool);
            inst fn TryGetPacketType(_cordl_type: __il::Gc<crate::System::Type>, packetType: __il::ByRefMut<u8>, subSerializer: __il::ByRefMut<__il::Gc<crate::GlobalNamespace::INetworkPacketSubSerializer_1<TData>>>) -> bool;
            inst fn UnregisterCallback<TPacket>(packetType: TType);
            inst fn UnregisterSubSerializer(packetType: TType, subSubSerializer: __il::Gc<crate::GlobalNamespace::INetworkPacketSubSerializer_1<TData>>);
            inst fn _ctor() = ".ctor";
            inst fn get_PacketProcessedHandler() -> __il::Gc<crate::GlobalNamespace::INetworkPacketProcessedHandler_1<TData>>;
            inst fn set_PacketProcessedHandler(value: __il::Gc<crate::GlobalNamespace::INetworkPacketProcessedHandler_1<TData>>);
        }
    }
}

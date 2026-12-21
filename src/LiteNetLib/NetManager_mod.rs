use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+NetManager")]
cordl_type! {
    #[il2cpp("LiteNetLib", "NetManager", feature = "LiteNetLib+NetManager")]
    class NetManager: __il::Il2CppObject {
        implements {
            crate::LiteNetLib::INetSocketListener,
            crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::LiteNetLib::NetPeer>>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _socket: __il::Gc<crate::LiteNetLib::NetSocket>,
            pub _logicThread: __il::Gc<crate::System::Threading::Thread>,
            pub _netEventsQueue: __il::Gc<crate::System::Collections::Generic::Queue_1<__il::Gc<crate::LiteNetLib::NetEvent>>>,
            pub _netEventsPool: __il::Gc<crate::System::Collections::Generic::Stack_1<__il::Gc<crate::LiteNetLib::NetEvent>>>,
            pub _netEventListener: __il::Gc<crate::LiteNetLib::INetEventListener>,
            pub _deliveryEventListener: __il::Gc<crate::LiteNetLib::IDeliveryEventListener>,
            pub _peersDict: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Net::IPEndPoint>, __il::Gc<crate::LiteNetLib::NetPeer>>>,
            pub _requestsDict: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Net::IPEndPoint>, __il::Gc<crate::LiteNetLib::ConnectionRequest>>>,
            pub _peersLock: __il::Gc<crate::System::Threading::ReaderWriterLockSlim>,
            pub _headPeer: __il::Gc<crate::LiteNetLib::NetPeer>,
            pub _connectedPeersCount: i32,
            pub _connectedPeerListCache: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::LiteNetLib::NetPeer>>>,
            pub _peersArray: __il::Gc<__il::Il2CppArray<__il::Gc<crate::LiteNetLib::NetPeer>>>,
            pub _extraPacketLayer: __il::Gc<crate::LiteNetLib::Layers::PacketLayerBase>,
            pub _lastPeerId: i32,
            pub _peerIds: __il::Gc<crate::System::Collections::Generic::Queue_1<i32>>,
            pub _channelsCount: u8,
            pub NetPacketPool: __il::Gc<crate::LiteNetLib::NetPacketPool>,
            pub UnconnectedMessagesEnabled: bool,
            pub NatPunchEnabled: bool,
            pub UpdateTime: i32,
            pub PingInterval: i32,
            pub DisconnectTimeout: i32,
            pub SimulatePacketLoss: bool,
            pub SimulateLatency: bool,
            pub SimulationPacketLossChance: i32,
            pub SimulationMinLatency: i32,
            pub SimulationMaxLatency: i32,
            pub UnsyncedEvents: bool,
            pub UnsyncedDeliveryEvent: bool,
            pub BroadcastReceiveEnabled: bool,
            pub ReconnectDelay: i32,
            pub MaxConnectAttempts: i32,
            pub ReuseAddress: bool,
            pub Statistics: __il::Gc<crate::LiteNetLib::NetStatistics>,
            pub EnableStatistics: bool,
            pub NatPunchModule: __il::Gc<crate::LiteNetLib::NatPunchModule>,
            pub AutoRecycle: bool,
            pub IPv6Enabled: bool,
            pub ThreadPriority: crate::System::Threading::ThreadPriority,
        }
        types {
            #[cfg(feature = "LiteNetLib+NetManager+IPEndPointComparer")]
            pub IPEndPointComparer = crate::LiteNetLib::NetManager_IPEndPointComparer;
            #[cfg(feature = "LiteNetLib+NetManager+NetPeerEnumerator")]
            pub NetPeerEnumerator = crate::LiteNetLib::NetManager_NetPeerEnumerator;
        }
        methods {
            inst fn AddPeer(peer: __il::Gc<crate::LiteNetLib::NetPeer>);
            inst fn Connect_IPEndPoint_Il2CppString2(target: __il::Gc<crate::System::Net::IPEndPoint>, key: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::LiteNetLib::NetPeer> = "Connect";
            inst fn Connect_IPEndPoint_NetDataWriter3(target: __il::Gc<crate::System::Net::IPEndPoint>, connectionData: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>) -> __il::Gc<crate::LiteNetLib::NetPeer> = "Connect";
            inst fn Connect_Il2CppString_i32_Il2CppString0(address: __il::Gc<__il::Il2CppString>, port: i32, key: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::LiteNetLib::NetPeer> = "Connect";
            inst fn Connect_Il2CppString_i32_NetDataWriter1(address: __il::Gc<__il::Il2CppString>, port: i32, connectionData: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>) -> __il::Gc<crate::LiteNetLib::NetPeer> = "Connect";
            inst fn ConnectionLatencyUpdated(fromPeer: __il::Gc<crate::LiteNetLib::NetPeer>, latency: i32);
            inst fn CreateEvent(_cordl_type: crate::LiteNetLib::NetEvent_EType, peer: __il::Gc<crate::LiteNetLib::NetPeer>, remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, errorCode: crate::System::Net::Sockets::SocketError, latency: i32, disconnectReason: crate::LiteNetLib::DisconnectReason, connectionRequest: __il::Gc<crate::LiteNetLib::ConnectionRequest>, deliveryMethod: crate::LiteNetLib::DeliveryMethod, readerSource: __il::Gc<crate::LiteNetLib::NetPacket>, userData: __il::Gc<__il::Il2CppObject>);
            inst fn CreateReceiveEvent(packet: __il::Gc<crate::LiteNetLib::NetPacket>, method: crate::LiteNetLib::DeliveryMethod, fromPeer: __il::Gc<crate::LiteNetLib::NetPeer>);
            inst fn DataReceived(reusableBuffer: __il::Gc<__il::Il2CppArray<u8>>, count: i32, remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>);
            inst fn DisconnectAll_0() = "DisconnectAll";
            inst fn DisconnectAll_Il2CppArray_i32_i32_1(data: __il::Gc<__il::Il2CppArray<u8>>, start: i32, count: i32) = "DisconnectAll";
            inst fn DisconnectPeerForce_DisconnectReason_SocketError_NetPacket0(peer: __il::Gc<crate::LiteNetLib::NetPeer>, reason: crate::LiteNetLib::DisconnectReason, socketErrorCode: crate::System::Net::Sockets::SocketError, eventData: __il::Gc<crate::LiteNetLib::NetPacket>) = "DisconnectPeerForce";
            inst fn DisconnectPeerForce_NetPeer1(peer: __il::Gc<crate::LiteNetLib::NetPeer>) = "DisconnectPeerForce";
            inst fn DisconnectPeer_DisconnectReason_SocketError__cordl_bool_Il2CppArray_i32_i32_NetPacket0(peer: __il::Gc<crate::LiteNetLib::NetPeer>, reason: crate::LiteNetLib::DisconnectReason, socketErrorCode: crate::System::Net::Sockets::SocketError, force: bool, data: __il::Gc<__il::Il2CppArray<u8>>, start: i32, count: i32, eventData: __il::Gc<crate::LiteNetLib::NetPacket>) = "DisconnectPeer";
            inst fn DisconnectPeer_Il2CppArray2(peer: __il::Gc<crate::LiteNetLib::NetPeer>, data: __il::Gc<__il::Il2CppArray<u8>>) = "DisconnectPeer";
            inst fn DisconnectPeer_Il2CppArray_i32_i32_4(peer: __il::Gc<crate::LiteNetLib::NetPeer>, data: __il::Gc<__il::Il2CppArray<u8>>, start: i32, count: i32) = "DisconnectPeer";
            inst fn DisconnectPeer_NetDataWriter3(peer: __il::Gc<crate::LiteNetLib::NetPeer>, writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>) = "DisconnectPeer";
            inst fn DisconnectPeer_NetPeer1(peer: __il::Gc<crate::LiteNetLib::NetPeer>) = "DisconnectPeer";
            inst fn Flush();
            inst fn GetEnumerator() -> crate::LiteNetLib::NetManager_NetPeerEnumerator;
            inst fn GetNextPeerId() -> i32;
            inst fn GetPeerById(id: i32) -> __il::Gc<crate::LiteNetLib::NetPeer>;
            inst fn GetPeersCount(peerState: crate::LiteNetLib::ConnectionState) -> i32;
            inst fn GetPeersNonAlloc(peers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::LiteNetLib::NetPeer>>>, peerState: crate::LiteNetLib::ConnectionState);
            inst fn LiteNetLib_INetSocketListener_OnMessageReceived(data: __il::Gc<__il::Il2CppArray<u8>>, length: i32, errorCode: crate::System::Net::Sockets::SocketError, remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>) = "LiteNetLib.INetSocketListener.OnMessageReceived";
            inst fn MessageDelivered(fromPeer: __il::Gc<crate::LiteNetLib::NetPeer>, userData: __il::Gc<__il::Il2CppObject>);
            ctor fn New(listener: __il::Gc<crate::LiteNetLib::INetEventListener>, extraPacketLayer: __il::Gc<crate::LiteNetLib::Layers::PacketLayerBase>);
            inst fn OnConnectionSolved(request: __il::Gc<crate::LiteNetLib::ConnectionRequest>, rejectData: __il::Gc<__il::Il2CppArray<u8>>, start: i32, length: i32) -> __il::Gc<crate::LiteNetLib::NetPeer>;
            inst fn PollEvents();
            inst fn ProcessConnectRequest(remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, netPeer: __il::Gc<crate::LiteNetLib::NetPeer>, connRequest: __il::Gc<crate::LiteNetLib::NetConnectRequestPacket>);
            inst fn ProcessEvent(evt: __il::Gc<crate::LiteNetLib::NetEvent>);
            inst fn RecycleEvent(evt: __il::Gc<crate::LiteNetLib::NetEvent>);
            inst fn RemovePeer(peer: __il::Gc<crate::LiteNetLib::NetPeer>);
            inst fn RemovePeerInternal(peer: __il::Gc<crate::LiteNetLib::NetPeer>);
            inst fn SendBroadcast_Il2CppArray1(data: __il::Gc<__il::Il2CppArray<u8>>, port: i32) -> bool = "SendBroadcast";
            inst fn SendBroadcast_Il2CppArray_i32_i32_2(data: __il::Gc<__il::Il2CppArray<u8>>, start: i32, length: i32, port: i32) -> bool = "SendBroadcast";
            inst fn SendBroadcast_NetDataWriter0(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, port: i32) -> bool = "SendBroadcast";
            inst fn SendRawAndRecycle(packet: __il::Gc<crate::LiteNetLib::NetPacket>, remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>) -> i32;
            inst fn SendRaw_Il2CppArray_i32_i32_IPEndPoint1(message: __il::Gc<__il::Il2CppArray<u8>>, start: i32, length: i32, remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>) -> i32 = "SendRaw";
            inst fn SendRaw_NetPacket_IPEndPoint0(packet: __il::Gc<crate::LiteNetLib::NetPacket>, remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>) -> i32 = "SendRaw";
            inst fn SendToAll_Il2CppArray_DeliveryMethod1(data: __il::Gc<__il::Il2CppArray<u8>>, options: crate::LiteNetLib::DeliveryMethod) = "SendToAll";
            inst fn SendToAll_Il2CppArray_DeliveryMethod_NetPeer7(data: __il::Gc<__il::Il2CppArray<u8>>, options: crate::LiteNetLib::DeliveryMethod, excludePeer: __il::Gc<crate::LiteNetLib::NetPeer>) = "SendToAll";
            inst fn SendToAll_Il2CppArray_i32_i32_DeliveryMethod2(data: __il::Gc<__il::Il2CppArray<u8>>, start: i32, length: i32, options: crate::LiteNetLib::DeliveryMethod) = "SendToAll";
            inst fn SendToAll_Il2CppArray_i32_i32_DeliveryMethod_NetPeer8(data: __il::Gc<__il::Il2CppArray<u8>>, start: i32, length: i32, options: crate::LiteNetLib::DeliveryMethod, excludePeer: __il::Gc<crate::LiteNetLib::NetPeer>) = "SendToAll";
            inst fn SendToAll_Il2CppArray_i32_i32_u8_DeliveryMethod5(data: __il::Gc<__il::Il2CppArray<u8>>, start: i32, length: i32, channelNumber: u8, options: crate::LiteNetLib::DeliveryMethod) = "SendToAll";
            inst fn SendToAll_Il2CppArray_i32_i32_u8_DeliveryMethod_NetPeer11(data: __il::Gc<__il::Il2CppArray<u8>>, start: i32, length: i32, channelNumber: u8, options: crate::LiteNetLib::DeliveryMethod, excludePeer: __il::Gc<crate::LiteNetLib::NetPeer>) = "SendToAll";
            inst fn SendToAll_Il2CppArray_u8_DeliveryMethod4(data: __il::Gc<__il::Il2CppArray<u8>>, channelNumber: u8, options: crate::LiteNetLib::DeliveryMethod) = "SendToAll";
            inst fn SendToAll_Il2CppArray_u8_DeliveryMethod_NetPeer10(data: __il::Gc<__il::Il2CppArray<u8>>, channelNumber: u8, options: crate::LiteNetLib::DeliveryMethod, excludePeer: __il::Gc<crate::LiteNetLib::NetPeer>) = "SendToAll";
            inst fn SendToAll_NetDataWriter_DeliveryMethod0(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, options: crate::LiteNetLib::DeliveryMethod) = "SendToAll";
            inst fn SendToAll_NetDataWriter_DeliveryMethod_NetPeer6(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, options: crate::LiteNetLib::DeliveryMethod, excludePeer: __il::Gc<crate::LiteNetLib::NetPeer>) = "SendToAll";
            inst fn SendToAll_NetDataWriter_u8_DeliveryMethod3(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, channelNumber: u8, options: crate::LiteNetLib::DeliveryMethod) = "SendToAll";
            inst fn SendToAll_NetDataWriter_u8_DeliveryMethod_NetPeer9(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, channelNumber: u8, options: crate::LiteNetLib::DeliveryMethod, excludePeer: __il::Gc<crate::LiteNetLib::NetPeer>) = "SendToAll";
            inst fn SendUnconnectedMessage_Il2CppArray_IPEndPoint0(message: __il::Gc<__il::Il2CppArray<u8>>, remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>) -> bool = "SendUnconnectedMessage";
            inst fn SendUnconnectedMessage_Il2CppArray_i32_i32_IPEndPoint2(message: __il::Gc<__il::Il2CppArray<u8>>, start: i32, length: i32, remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>) -> bool = "SendUnconnectedMessage";
            inst fn SendUnconnectedMessage_NetDataWriter_IPEndPoint1(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>) -> bool = "SendUnconnectedMessage";
            inst fn Start_0() -> bool = "Start";
            inst fn Start_IPAddress_IPAddress_i32_1(addressIPv4: __il::Gc<crate::System::Net::IPAddress>, addressIPv6: __il::Gc<crate::System::Net::IPAddress>, port: i32) -> bool = "Start";
            inst fn Start_Il2CppString_Il2CppString_i32_2(addressIPv4: __il::Gc<__il::Il2CppString>, addressIPv6: __il::Gc<__il::Il2CppString>, port: i32) -> bool = "Start";
            inst fn Start_i32_3(port: i32) -> bool = "Start";
            inst fn Stop_0() = "Stop";
            inst fn Stop__cordl_bool1(sendDisconnectMessages: bool) = "Stop";
            inst fn System_Collections_Generic_IEnumerable_LiteNetLib_NetPeer__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::LiteNetLib::NetPeer>>> = "System.Collections.Generic.IEnumerable<LiteNetLib.NetPeer>.GetEnumerator";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn TryGetPeer(endPoint: __il::Gc<crate::System::Net::IPEndPoint>, peer: __il::ByRefMut<__il::Gc<crate::LiteNetLib::NetPeer>>) -> bool;
            inst fn UpdateLogic();
            inst fn _ctor(listener: __il::Gc<crate::LiteNetLib::INetEventListener>, extraPacketLayer: __il::Gc<crate::LiteNetLib::Layers::PacketLayerBase>) = ".ctor";
            inst fn get_ChannelsCount() -> u8;
            inst fn get_ConnectedPeerList() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::LiteNetLib::NetPeer>>>;
            inst fn get_ConnectedPeersCount() -> i32;
            inst fn get_FirstPeer() -> __il::Gc<crate::LiteNetLib::NetPeer>;
            inst fn get_IsRunning() -> bool;
            inst fn get_LocalPort() -> i32;
            inst fn set_ChannelsCount(value: u8);
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+NetManager+IPEndPointComparer")]
cordl_type! {
    #[il2cpp("LiteNetLib", "NetManager/IPEndPointComparer", feature = "LiteNetLib+NetManager+IPEndPointComparer")]
    class NetManager_IPEndPointComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEqualityComparer_1<__il::Gc<crate::System::Net::IPEndPoint>>,
        }
        methods {
            inst fn Equals(x: __il::Gc<crate::System::Net::IPEndPoint>, y: __il::Gc<crate::System::Net::IPEndPoint>) -> bool;
            inst fn GetHashCode(obj: __il::Gc<crate::System::Net::IPEndPoint>) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+NetManager+NetPeerEnumerator")]
cordl_type! {
    #[il2cpp("LiteNetLib", "NetManager/NetPeerEnumerator", feature = "LiteNetLib+NetManager+NetPeerEnumerator")]
    struct NetManager_NetPeerEnumerator {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::LiteNetLib::NetPeer>>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub _initialPeer: __il::Gc<crate::LiteNetLib::NetPeer>,
            pub _p: __il::Gc<crate::LiteNetLib::NetPeer>,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(p: __il::Gc<crate::LiteNetLib::NetPeer>) = ".ctor";
            inst fn get_Current() -> __il::Gc<crate::LiteNetLib::NetPeer>;
        }
    }
}

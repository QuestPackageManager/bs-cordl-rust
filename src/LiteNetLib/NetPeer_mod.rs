use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+NetPeer")]
cordl_type! {
    #[il2cpp("LiteNetLib", "NetPeer", feature = "LiteNetLib+NetPeer")]
    class NetPeer: __il::Il2CppObject {
        fields {
            pub _rtt: i32,
            pub _avgRtt: i32,
            pub _rttCount: i32,
            pub _resendDelay: f64,
            pub _pingSendTimer: i32,
            pub _rttResetTimer: i32,
            pub _pingTimer: __il::Gc<crate::System::Diagnostics::Stopwatch>,
            pub _timeSinceLastPacket: i32,
            pub _remoteDelta: i64,
            pub _packetPool: __il::Gc<crate::LiteNetLib::NetPacketPool>,
            pub _flushLock: __il::Gc<__il::Il2CppObject>,
            pub _sendLock: __il::Gc<__il::Il2CppObject>,
            pub _shutdownLock: __il::Gc<__il::Il2CppObject>,
            pub NextPeer: __il::Gc<crate::LiteNetLib::NetPeer>,
            pub PrevPeer: __il::Gc<crate::LiteNetLib::NetPeer>,
            pub _unreliableChannel: __il::Gc<crate::System::Collections::Generic::Queue_1<__il::Gc<crate::LiteNetLib::NetPacket>>>,
            pub _channels: __il::Gc<__il::Il2CppArray<__il::Gc<crate::LiteNetLib::BaseChannel>>>,
            pub _headChannel: __il::Gc<crate::LiteNetLib::BaseChannel>,
            pub _mtu: i32,
            pub _mtuIdx: i32,
            pub _finishMtu: bool,
            pub _mtuCheckTimer: i32,
            pub _mtuCheckAttempts: i32,
            pub _mtuMutex: __il::Gc<__il::Il2CppObject>,
            pub _fragmentId: u16,
            pub _holdedFragments: __il::Gc<crate::System::Collections::Generic::Dictionary_2<u16, __il::Gc<crate::LiteNetLib::NetPeer_IncomingFragments>>>,
            pub _deliveredFramgnets: __il::Gc<crate::System::Collections::Generic::Dictionary_2<u16, u16>>,
            pub _mergeData: __il::Gc<crate::LiteNetLib::NetPacket>,
            pub _mergePos: i32,
            pub _mergeCount: i32,
            pub _connectAttempts: i32,
            pub _connectTimer: i32,
            pub _connectTime: i64,
            pub _connectNum: u8,
            pub _connectionState: crate::LiteNetLib::ConnectionState,
            pub _shutdownPacket: __il::Gc<crate::LiteNetLib::NetPacket>,
            pub _shutdownTimer: i32,
            pub _pingPacket: __il::Gc<crate::LiteNetLib::NetPacket>,
            pub _pongPacket: __il::Gc<crate::LiteNetLib::NetPacket>,
            pub _connectRequestPacket: __il::Gc<crate::LiteNetLib::NetPacket>,
            pub _connectAcceptPacket: __il::Gc<crate::LiteNetLib::NetPacket>,
            pub EndPoint: __il::Gc<crate::System::Net::IPEndPoint>,
            pub NetManager: __il::Gc<crate::LiteNetLib::NetManager>,
            pub Id: i32,
            pub Tag: __il::Gc<__il::Il2CppObject>,
            pub Statistics: __il::Gc<crate::LiteNetLib::NetStatistics>,
        }
        consts {
            MaxMtuCheckAttempts: i32 = 4i32;
            MtuCheckDelay: i32 = 1000i32;
            ShutdownDelay: i32 = 300i32;
        }
        types {
            #[cfg(feature = "LiteNetLib+NetPeer+IncomingFragments")]
            pub IncomingFragments = crate::LiteNetLib::NetPeer_IncomingFragments;
        }
        methods {
            inst fn AddReliablePacket(method: crate::LiteNetLib::DeliveryMethod, p: __il::Gc<crate::LiteNetLib::NetPacket>);
            inst fn CreateChannel(idx: u8) -> __il::Gc<crate::LiteNetLib::BaseChannel>;
            inst fn Disconnect_3() = "Disconnect";
            inst fn Disconnect_Il2CppArray0(data: __il::Gc<__il::Il2CppArray<u8>>) = "Disconnect";
            inst fn Disconnect_Il2CppArray_i32_i32_2(data: __il::Gc<__il::Il2CppArray<u8>>, start: i32, count: i32) = "Disconnect";
            inst fn Disconnect_NetDataWriter1(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>) = "Disconnect";
            inst fn Flush();
            inst fn GetMaxSinglePacketSize(options: crate::LiteNetLib::DeliveryMethod) -> i32;
            inst fn GetPacketsCountInReliableQueue(channelNumber: u8, ordered: bool) -> i32;
            ctor fn New_NetManager_IPEndPoint_i32_0(netManager: __il::Gc<crate::LiteNetLib::NetManager>, remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, id: i32);
            ctor fn New_i64_u8_2(netManager: __il::Gc<crate::LiteNetLib::NetManager>, remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, id: i32, connectId: i64, connectNum: u8);
            ctor fn New_u8_NetDataWriter1(netManager: __il::Gc<crate::LiteNetLib::NetManager>, remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, id: i32, connectNum: u8, connectData: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn ProcessConnectAccept(packet: __il::Gc<crate::LiteNetLib::NetConnectAcceptPacket>) -> bool;
            inst fn ProcessConnectRequest(connRequest: __il::Gc<crate::LiteNetLib::NetConnectRequestPacket>) -> crate::LiteNetLib::ConnectRequestResult;
            inst fn ProcessDisconnect(packet: __il::Gc<crate::LiteNetLib::NetPacket>) -> crate::LiteNetLib::DisconnectResult;
            inst fn ProcessMtuPacket(packet: __il::Gc<crate::LiteNetLib::NetPacket>);
            inst fn ProcessPacket(packet: __il::Gc<crate::LiteNetLib::NetPacket>);
            inst fn RecycleAndDeliver(packet: __il::Gc<crate::LiteNetLib::NetPacket>);
            inst fn Reject(connectionId: i64, connectionNumber: u8, data: __il::Gc<__il::Il2CppArray<u8>>, start: i32, length: i32);
            inst fn SendInternal(data: __il::Gc<__il::Il2CppArray<u8>>, start: i32, length: i32, channelNumber: u8, deliveryMethod: crate::LiteNetLib::DeliveryMethod, userData: __il::Gc<__il::Il2CppObject>);
            inst fn SendMerged();
            inst fn SendUserData(packet: __il::Gc<crate::LiteNetLib::NetPacket>);
            inst fn SendWithDeliveryEvent_Il2CppArray_i32_i32_u8_DeliveryMethod_Il2CppObject1(data: __il::Gc<__il::Il2CppArray<u8>>, start: i32, length: i32, channelNumber: u8, deliveryMethod: crate::LiteNetLib::DeliveryMethod, userData: __il::Gc<__il::Il2CppObject>) = "SendWithDeliveryEvent";
            inst fn SendWithDeliveryEvent_Il2CppArray_u8_DeliveryMethod_Il2CppObject0(data: __il::Gc<__il::Il2CppArray<u8>>, channelNumber: u8, deliveryMethod: crate::LiteNetLib::DeliveryMethod, userData: __il::Gc<__il::Il2CppObject>) = "SendWithDeliveryEvent";
            inst fn SendWithDeliveryEvent_NetDataWriter_u8_DeliveryMethod_Il2CppObject2(dataWriter: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, channelNumber: u8, deliveryMethod: crate::LiteNetLib::DeliveryMethod, userData: __il::Gc<__il::Il2CppObject>) = "SendWithDeliveryEvent";
            inst fn Send_Il2CppArray_DeliveryMethod0(data: __il::Gc<__il::Il2CppArray<u8>>, deliveryMethod: crate::LiteNetLib::DeliveryMethod) = "Send";
            inst fn Send_Il2CppArray_i32_i32_DeliveryMethod2(data: __il::Gc<__il::Il2CppArray<u8>>, start: i32, length: i32, options: crate::LiteNetLib::DeliveryMethod) = "Send";
            inst fn Send_Il2CppArray_i32_i32_u8_DeliveryMethod5(data: __il::Gc<__il::Il2CppArray<u8>>, start: i32, length: i32, channelNumber: u8, deliveryMethod: crate::LiteNetLib::DeliveryMethod) = "Send";
            inst fn Send_Il2CppArray_u8_DeliveryMethod3(data: __il::Gc<__il::Il2CppArray<u8>>, channelNumber: u8, deliveryMethod: crate::LiteNetLib::DeliveryMethod) = "Send";
            inst fn Send_NetDataWriter_DeliveryMethod1(dataWriter: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, deliveryMethod: crate::LiteNetLib::DeliveryMethod) = "Send";
            inst fn Send_NetDataWriter_u8_DeliveryMethod4(dataWriter: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, channelNumber: u8, deliveryMethod: crate::LiteNetLib::DeliveryMethod) = "Send";
            inst fn SetMtu(mtuIdx: i32);
            inst fn Shutdown(data: __il::Gc<__il::Il2CppArray<u8>>, start: i32, length: i32, force: bool) -> crate::LiteNetLib::ShutdownResult;
            inst fn Update(deltaTime: i32);
            inst fn UpdateMtuLogic(deltaTime: i32);
            inst fn UpdateRoundTripTime(roundTripTime: i32);
            inst fn _ctor_NetManager_IPEndPoint_i32_0(netManager: __il::Gc<crate::LiteNetLib::NetManager>, remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, id: i32) = ".ctor";
            inst fn _ctor_i64_u8_2(netManager: __il::Gc<crate::LiteNetLib::NetManager>, remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, id: i32, connectId: i64, connectNum: u8) = ".ctor";
            inst fn _ctor_u8_NetDataWriter1(netManager: __il::Gc<crate::LiteNetLib::NetManager>, remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, id: i32, connectNum: u8, connectData: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>) = ".ctor";
            inst fn get_ConnectTime() -> i64;
            inst fn get_ConnectionNum() -> u8;
            inst fn get_ConnectionState() -> crate::LiteNetLib::ConnectionState;
            inst fn get_Mtu() -> i32;
            inst fn get_Ping() -> i32;
            inst fn get_RemoteTimeDelta() -> i64;
            inst fn get_RemoteUtcTime() -> crate::System::DateTime;
            inst fn get_ResendDelay() -> f64;
            inst fn get_TimeSinceLastPacket() -> i32;
            inst fn set_ConnectionNum(value: u8);
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+NetPeer+IncomingFragments")]
cordl_type! {
    #[il2cpp("LiteNetLib", "NetPeer/IncomingFragments", feature = "LiteNetLib+NetPeer+IncomingFragments")]
    class NetPeer_IncomingFragments: __il::Il2CppObject {
        fields {
            pub Fragments: __il::Gc<__il::Il2CppArray<__il::Gc<crate::LiteNetLib::NetPacket>>>,
            pub ReceivedCount: i32,
            pub TotalSize: i32,
            pub ChannelId: u8,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}

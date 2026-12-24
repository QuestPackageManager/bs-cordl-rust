use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+INetEventListener")]
cordl_type! {
    #[il2cpp("LiteNetLib", "INetEventListener", feature = "LiteNetLib+INetEventListener")]
    interface INetEventListener, contract = INetEventListener_Methods {
        methods {
            virtual(6) fn OnConnectionRequest(request: __il::Gc<crate::LiteNetLib::ConnectionRequest>);
            virtual(2) fn OnNetworkError(endPoint: __il::Gc<crate::System::Net::IPEndPoint>, socketError: crate::System::Net::Sockets::SocketError);
            virtual(5) fn OnNetworkLatencyUpdate(peer: __il::Gc<crate::LiteNetLib::NetPeer>, latency: i32);
            virtual(3) fn OnNetworkReceive(peer: __il::Gc<crate::LiteNetLib::NetPeer>, reader: __il::Gc<crate::LiteNetLib::NetPacketReader>, deliveryMethod: crate::LiteNetLib::DeliveryMethod);
            virtual(4) fn OnNetworkReceiveUnconnected(remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, reader: __il::Gc<crate::LiteNetLib::NetPacketReader>, messageType: crate::LiteNetLib::UnconnectedMessageType);
            virtual(0) fn OnPeerConnected(peer: __il::Gc<crate::LiteNetLib::NetPeer>);
            virtual(1) fn OnPeerDisconnected(peer: __il::Gc<crate::LiteNetLib::NetPeer>, disconnectInfo: crate::LiteNetLib::DisconnectInfo);
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+EventBasedNetListener")]
cordl_type! {
    #[il2cpp("LiteNetLib", "EventBasedNetListener", feature = "LiteNetLib+EventBasedNetListener")]
    class EventBasedNetListener: __il::Il2CppObject {
        implements {
            crate::LiteNetLib::IDeliveryEventListener,
            crate::LiteNetLib::INetEventListener,
        }
        fields {
            pub PeerConnectedEvent: __il::Gc<crate::LiteNetLib::EventBasedNetListener_OnPeerConnected>,
            pub PeerDisconnectedEvent: __il::Gc<crate::LiteNetLib::EventBasedNetListener_OnPeerDisconnected>,
            pub NetworkErrorEvent: __il::Gc<crate::LiteNetLib::EventBasedNetListener_OnNetworkError>,
            pub NetworkReceiveEvent: __il::Gc<crate::LiteNetLib::EventBasedNetListener_OnNetworkReceive>,
            pub NetworkReceiveUnconnectedEvent: __il::Gc<crate::LiteNetLib::EventBasedNetListener_OnNetworkReceiveUnconnected>,
            pub NetworkLatencyUpdateEvent: __il::Gc<crate::LiteNetLib::EventBasedNetListener_OnNetworkLatencyUpdate>,
            pub ConnectionRequestEvent: __il::Gc<crate::LiteNetLib::EventBasedNetListener_OnConnectionRequest>,
            pub DeliveryEvent: __il::Gc<crate::LiteNetLib::EventBasedNetListener_OnDeliveryEvent>,
        }
        types {
            #[cfg(feature = "LiteNetLib+EventBasedNetListener+OnConnectionRequest")]
            pub OnConnectionRequest = crate::LiteNetLib::EventBasedNetListener_OnConnectionRequest;
            #[cfg(feature = "LiteNetLib+EventBasedNetListener+OnDeliveryEvent")]
            pub OnDeliveryEvent = crate::LiteNetLib::EventBasedNetListener_OnDeliveryEvent;
            #[cfg(feature = "LiteNetLib+EventBasedNetListener+OnNetworkError")]
            pub OnNetworkError = crate::LiteNetLib::EventBasedNetListener_OnNetworkError;
            #[cfg(feature = "LiteNetLib+EventBasedNetListener+OnNetworkLatencyUpdate")]
            pub OnNetworkLatencyUpdate = crate::LiteNetLib::EventBasedNetListener_OnNetworkLatencyUpdate;
            #[cfg(feature = "LiteNetLib+EventBasedNetListener+OnNetworkReceive")]
            pub OnNetworkReceive = crate::LiteNetLib::EventBasedNetListener_OnNetworkReceive;
            #[cfg(feature = "LiteNetLib+EventBasedNetListener+OnNetworkReceiveUnconnected")]
            pub OnNetworkReceiveUnconnected = crate::LiteNetLib::EventBasedNetListener_OnNetworkReceiveUnconnected;
            #[cfg(feature = "LiteNetLib+EventBasedNetListener+OnPeerConnected")]
            pub OnPeerConnected = crate::LiteNetLib::EventBasedNetListener_OnPeerConnected;
            #[cfg(feature = "LiteNetLib+EventBasedNetListener+OnPeerDisconnected")]
            pub OnPeerDisconnected = crate::LiteNetLib::EventBasedNetListener_OnPeerDisconnected;
        }
        methods {
            inst fn ClearConnectionRequestEvent();
            inst fn ClearDeliveryEvent();
            inst fn ClearNetworkErrorEvent();
            inst fn ClearNetworkLatencyUpdateEvent();
            inst fn ClearNetworkReceiveEvent();
            inst fn ClearNetworkReceiveUnconnectedEvent();
            inst fn ClearPeerConnectedEvent();
            inst fn ClearPeerDisconnectedEvent();
            inst fn LiteNetLib_IDeliveryEventListener_OnMessageDelivered(peer: __il::Gc<crate::LiteNetLib::NetPeer>, userData: __il::Gc<__il::Il2CppObject>) = "LiteNetLib.IDeliveryEventListener.OnMessageDelivered";
            inst fn LiteNetLib_INetEventListener_OnConnectionRequest(request: __il::Gc<crate::LiteNetLib::ConnectionRequest>) = "LiteNetLib.INetEventListener.OnConnectionRequest";
            inst fn LiteNetLib_INetEventListener_OnNetworkError(endPoint: __il::Gc<crate::System::Net::IPEndPoint>, socketErrorCode: crate::System::Net::Sockets::SocketError) = "LiteNetLib.INetEventListener.OnNetworkError";
            inst fn LiteNetLib_INetEventListener_OnNetworkLatencyUpdate(peer: __il::Gc<crate::LiteNetLib::NetPeer>, latency: i32) = "LiteNetLib.INetEventListener.OnNetworkLatencyUpdate";
            inst fn LiteNetLib_INetEventListener_OnNetworkReceive(peer: __il::Gc<crate::LiteNetLib::NetPeer>, reader: __il::Gc<crate::LiteNetLib::NetPacketReader>, deliveryMethod: crate::LiteNetLib::DeliveryMethod) = "LiteNetLib.INetEventListener.OnNetworkReceive";
            inst fn LiteNetLib_INetEventListener_OnNetworkReceiveUnconnected(remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, reader: __il::Gc<crate::LiteNetLib::NetPacketReader>, messageType: crate::LiteNetLib::UnconnectedMessageType) = "LiteNetLib.INetEventListener.OnNetworkReceiveUnconnected";
            inst fn LiteNetLib_INetEventListener_OnPeerConnected(peer: __il::Gc<crate::LiteNetLib::NetPeer>) = "LiteNetLib.INetEventListener.OnPeerConnected";
            inst fn LiteNetLib_INetEventListener_OnPeerDisconnected(peer: __il::Gc<crate::LiteNetLib::NetPeer>, disconnectInfo: crate::LiteNetLib::DisconnectInfo) = "LiteNetLib.INetEventListener.OnPeerDisconnected";
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn add_ConnectionRequestEvent(value: __il::Gc<crate::LiteNetLib::EventBasedNetListener_OnConnectionRequest>);
            inst fn add_DeliveryEvent(value: __il::Gc<crate::LiteNetLib::EventBasedNetListener_OnDeliveryEvent>);
            inst fn add_NetworkErrorEvent(value: __il::Gc<crate::LiteNetLib::EventBasedNetListener_OnNetworkError>);
            inst fn add_NetworkLatencyUpdateEvent(value: __il::Gc<crate::LiteNetLib::EventBasedNetListener_OnNetworkLatencyUpdate>);
            inst fn add_NetworkReceiveEvent(value: __il::Gc<crate::LiteNetLib::EventBasedNetListener_OnNetworkReceive>);
            inst fn add_NetworkReceiveUnconnectedEvent(value: __il::Gc<crate::LiteNetLib::EventBasedNetListener_OnNetworkReceiveUnconnected>);
            inst fn add_PeerConnectedEvent(value: __il::Gc<crate::LiteNetLib::EventBasedNetListener_OnPeerConnected>);
            inst fn add_PeerDisconnectedEvent(value: __il::Gc<crate::LiteNetLib::EventBasedNetListener_OnPeerDisconnected>);
            inst fn remove_ConnectionRequestEvent(value: __il::Gc<crate::LiteNetLib::EventBasedNetListener_OnConnectionRequest>);
            inst fn remove_DeliveryEvent(value: __il::Gc<crate::LiteNetLib::EventBasedNetListener_OnDeliveryEvent>);
            inst fn remove_NetworkErrorEvent(value: __il::Gc<crate::LiteNetLib::EventBasedNetListener_OnNetworkError>);
            inst fn remove_NetworkLatencyUpdateEvent(value: __il::Gc<crate::LiteNetLib::EventBasedNetListener_OnNetworkLatencyUpdate>);
            inst fn remove_NetworkReceiveEvent(value: __il::Gc<crate::LiteNetLib::EventBasedNetListener_OnNetworkReceive>);
            inst fn remove_NetworkReceiveUnconnectedEvent(value: __il::Gc<crate::LiteNetLib::EventBasedNetListener_OnNetworkReceiveUnconnected>);
            inst fn remove_PeerConnectedEvent(value: __il::Gc<crate::LiteNetLib::EventBasedNetListener_OnPeerConnected>);
            inst fn remove_PeerDisconnectedEvent(value: __il::Gc<crate::LiteNetLib::EventBasedNetListener_OnPeerDisconnected>);
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+EventBasedNetListener+OnConnectionRequest")]
cordl_type! {
    #[il2cpp("LiteNetLib", "EventBasedNetListener/OnConnectionRequest", feature = "LiteNetLib+EventBasedNetListener+OnConnectionRequest")]
    class EventBasedNetListener_OnConnectionRequest: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(request: __il::Gc<crate::LiteNetLib::ConnectionRequest>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(request: __il::Gc<crate::LiteNetLib::ConnectionRequest>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+EventBasedNetListener+OnDeliveryEvent")]
cordl_type! {
    #[il2cpp("LiteNetLib", "EventBasedNetListener/OnDeliveryEvent", feature = "LiteNetLib+EventBasedNetListener+OnDeliveryEvent")]
    class EventBasedNetListener_OnDeliveryEvent: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(peer: __il::Gc<crate::LiteNetLib::NetPeer>, userData: __il::Gc<__il::Il2CppObject>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(peer: __il::Gc<crate::LiteNetLib::NetPeer>, userData: __il::Gc<__il::Il2CppObject>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+EventBasedNetListener+OnNetworkError")]
cordl_type! {
    #[il2cpp("LiteNetLib", "EventBasedNetListener/OnNetworkError", feature = "LiteNetLib+EventBasedNetListener+OnNetworkError")]
    class EventBasedNetListener_OnNetworkError: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(endPoint: __il::Gc<crate::System::Net::IPEndPoint>, socketError: crate::System::Net::Sockets::SocketError, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(endPoint: __il::Gc<crate::System::Net::IPEndPoint>, socketError: crate::System::Net::Sockets::SocketError);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+EventBasedNetListener+OnNetworkLatencyUpdate")]
cordl_type! {
    #[il2cpp("LiteNetLib", "EventBasedNetListener/OnNetworkLatencyUpdate", feature = "LiteNetLib+EventBasedNetListener+OnNetworkLatencyUpdate")]
    class EventBasedNetListener_OnNetworkLatencyUpdate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(peer: __il::Gc<crate::LiteNetLib::NetPeer>, latency: i32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(peer: __il::Gc<crate::LiteNetLib::NetPeer>, latency: i32);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+EventBasedNetListener+OnNetworkReceive")]
cordl_type! {
    #[il2cpp("LiteNetLib", "EventBasedNetListener/OnNetworkReceive", feature = "LiteNetLib+EventBasedNetListener+OnNetworkReceive")]
    class EventBasedNetListener_OnNetworkReceive: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(peer: __il::Gc<crate::LiteNetLib::NetPeer>, reader: __il::Gc<crate::LiteNetLib::NetPacketReader>, deliveryMethod: crate::LiteNetLib::DeliveryMethod, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(peer: __il::Gc<crate::LiteNetLib::NetPeer>, reader: __il::Gc<crate::LiteNetLib::NetPacketReader>, deliveryMethod: crate::LiteNetLib::DeliveryMethod);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+EventBasedNetListener+OnNetworkReceiveUnconnected")]
cordl_type! {
    #[il2cpp("LiteNetLib", "EventBasedNetListener/OnNetworkReceiveUnconnected", feature = "LiteNetLib+EventBasedNetListener+OnNetworkReceiveUnconnected")]
    class EventBasedNetListener_OnNetworkReceiveUnconnected: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, reader: __il::Gc<crate::LiteNetLib::NetPacketReader>, messageType: crate::LiteNetLib::UnconnectedMessageType, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, reader: __il::Gc<crate::LiteNetLib::NetPacketReader>, messageType: crate::LiteNetLib::UnconnectedMessageType);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+EventBasedNetListener+OnPeerConnected")]
cordl_type! {
    #[il2cpp("LiteNetLib", "EventBasedNetListener/OnPeerConnected", feature = "LiteNetLib+EventBasedNetListener+OnPeerConnected")]
    class EventBasedNetListener_OnPeerConnected: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(peer: __il::Gc<crate::LiteNetLib::NetPeer>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(peer: __il::Gc<crate::LiteNetLib::NetPeer>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+EventBasedNetListener+OnPeerDisconnected")]
cordl_type! {
    #[il2cpp("LiteNetLib", "EventBasedNetListener/OnPeerDisconnected", feature = "LiteNetLib+EventBasedNetListener+OnPeerDisconnected")]
    class EventBasedNetListener_OnPeerDisconnected: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(peer: __il::Gc<crate::LiteNetLib::NetPeer>, disconnectInfo: crate::LiteNetLib::DisconnectInfo, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(peer: __il::Gc<crate::LiteNetLib::NetPeer>, disconnectInfo: crate::LiteNetLib::DisconnectInfo);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}

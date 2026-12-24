use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+INetSocketListener")]
cordl_type! {
    #[il2cpp("LiteNetLib", "INetSocketListener", feature = "LiteNetLib+INetSocketListener")]
    interface INetSocketListener, contract = INetSocketListener_Methods {
        methods {
            virtual(0) fn OnMessageReceived(data: __il::Gc<__il::Il2CppArray<u8>>, length: i32, errorCode: crate::System::Net::Sockets::SocketError, remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>);
        }
    }
}

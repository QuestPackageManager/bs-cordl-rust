use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+DisconnectInfo")]
cordl_type! {
    #[il2cpp("LiteNetLib", "DisconnectInfo", feature = "LiteNetLib+DisconnectInfo")]
    struct DisconnectInfo {
        fields {
            pub Reason: crate::LiteNetLib::DisconnectReason,
            pub SocketErrorCode: crate::System::Net::Sockets::SocketError,
            pub AdditionalData: __il::Gc<crate::LiteNetLib::NetPacketReader>,
        }
    }
}

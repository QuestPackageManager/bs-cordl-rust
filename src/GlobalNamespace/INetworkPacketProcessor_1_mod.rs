use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_INetworkPacketProcessor_1")]
cordl_type! {
    #[il2cpp("", "INetworkPacketProcessor`1", feature = "INetworkPacketProcessor_1")]
    interface INetworkPacketProcessor_1<TData>, contract = INetworkPacketProcessor_1_Methods {
        methods {
            virtual(0) fn get_PacketProcessedHandler() -> __il::Gc<crate::GlobalNamespace::INetworkPacketProcessedHandler_1<TData>>;
            virtual(1) fn set_PacketProcessedHandler(value: __il::Gc<crate::GlobalNamespace::INetworkPacketProcessedHandler_1<TData>>);
        }
    }
}

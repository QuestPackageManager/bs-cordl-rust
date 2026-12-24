use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_INetworkPacketProcessedHandler_1")]
cordl_type! {
    #[il2cpp("", "INetworkPacketProcessedHandler`1", feature = "INetworkPacketProcessedHandler_1")]
    interface INetworkPacketProcessedHandler_1<TData>, contract = INetworkPacketProcessedHandler_1_Methods {
        methods {
            virtual(0) fn HandlePacketProcessed(typeName: __il::Gc<__il::Il2CppString>, data: TData);
        }
    }
}

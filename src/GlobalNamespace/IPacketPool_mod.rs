use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IPacketPool")]
cordl_type! {
    #[il2cpp("", "IPacketPool", feature = "IPacketPool")]
    interface IPacketPool, contract = IPacketPool_Methods {
        methods {
            virtual(2) fn Clear();
            virtual(1) fn Fill();
            virtual(0) fn Release(t: __il::Gc<crate::GlobalNamespace::IPoolablePacket>);
        }
    }
}

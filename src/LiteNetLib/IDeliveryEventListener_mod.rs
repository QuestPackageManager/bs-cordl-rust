use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+IDeliveryEventListener")]
cordl_type! {
    #[il2cpp("LiteNetLib", "IDeliveryEventListener", feature = "LiteNetLib+IDeliveryEventListener")]
    interface IDeliveryEventListener, contract = IDeliveryEventListener_Methods {
        methods {
            virtual(0) fn OnMessageDelivered(peer: __il::Gc<crate::LiteNetLib::NetPeer>, userData: __il::Gc<__il::Il2CppObject>);
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IConnection")]
cordl_type! {
    #[il2cpp("", "IConnection", feature = "IConnection")]
    interface IConnection, contract = IConnection_Methods {
        methods {
            virtual(5) fn Disconnect();
            virtual(4) fn Send(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, deliveryMethod: crate::BGNet::Core::DeliveryMethod);
            virtual(3) fn get_compatibilityVersion() -> __il::Gc<__il::Il2CppString>;
            virtual(2) fn get_isConnectionOwner() -> bool;
            virtual(0) fn get_userId() -> __il::Gc<__il::Il2CppString>;
            virtual(1) fn get_userName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IConnectionRequestHandler")]
cordl_type! {
    #[il2cpp("", "IConnectionRequestHandler", feature = "IConnectionRequestHandler")]
    interface IConnectionRequestHandler, contract = IConnectionRequestHandler_Methods {
        methods {
            virtual(0) fn GetConnectionMessage(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, userId: __il::Gc<__il::Il2CppString>, userName: __il::Gc<__il::Il2CppString>, isConnectionOwner: bool, compatibilityVersion: __il::Gc<__il::Il2CppString>);
            virtual(1) fn ValidateConnectionMessage(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, userId: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, userName: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, isConnectionOwner: __il::ByRefMut<bool>, compatibilityVersion: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
        }
    }
}

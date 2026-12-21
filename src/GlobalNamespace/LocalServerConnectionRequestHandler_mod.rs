use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LocalServerConnectionRequestHandler")]
cordl_type! {
    #[il2cpp("", "LocalServerConnectionRequestHandler", feature = "LocalServerConnectionRequestHandler")]
    class LocalServerConnectionRequestHandler: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IConnectionRequestHandler,
        }
        methods {
            inst fn GetConnectionMessage(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, userId: __il::Gc<__il::Il2CppString>, userName: __il::Gc<__il::Il2CppString>, isConnectionOwner: bool, compatibilityVersion: __il::Gc<__il::Il2CppString>);
            ctor fn New();
            inst fn ValidateConnectionMessage(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, userId: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, userName: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, isConnectionOwner: __il::ByRefMut<bool>, compatibilityVersion: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}

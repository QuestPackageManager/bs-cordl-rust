use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameLiftClientConnectionRequestHandler")]
cordl_type! {
    #[il2cpp("", "GameLiftClientConnectionRequestHandler", feature = "GameLiftClientConnectionRequestHandler")]
    class GameLiftClientConnectionRequestHandler: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IConnectionRequestHandler,
        }
        fields {
            pub _playerSessionId_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn GetConnectionMessage(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, userId: __il::Gc<__il::Il2CppString>, userName: __il::Gc<__il::Il2CppString>, isConnectionOwner: bool, compatibilityVersion: __il::Gc<__il::Il2CppString>);
            ctor fn New();
            inst fn ValidateConnectionMessage(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>, userId: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, userName: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, isConnectionOwner: __il::ByRefMut<bool>, compatibilityVersion: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_playerSessionId() -> __il::Gc<__il::Il2CppString>;
            inst fn set_playerSessionId(value: __il::Gc<__il::Il2CppString>);
        }
    }
}

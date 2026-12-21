use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayersLobbyPermissionConfigurationNetSerializable")]
cordl_type! {
    #[il2cpp("", "PlayersLobbyPermissionConfigurationNetSerializable", feature = "PlayersLobbyPermissionConfigurationNetSerializable")]
    class PlayersLobbyPermissionConfigurationNetSerializable: crate::GlobalNamespace::PoolableSerializable {
        fields {
            pub _playersPermission: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::PlayerLobbyPermissionConfigurationNetSerializable>>>,
        }
        methods {
            virtual(11) fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            inst fn Init(playersPermission: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::PlayerLobbyPermissionConfigurationNetSerializable>>>) -> __il::Gc<crate::GlobalNamespace::PlayersLobbyPermissionConfigurationNetSerializable>;
            ctor fn New();
            static fn Obtain() -> __il::Gc<crate::GlobalNamespace::PlayersLobbyPermissionConfigurationNetSerializable>;
            virtual(9) fn Release();
            virtual(8) fn Retain();
            virtual(10) fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor() = ".ctor";
            inst fn get_playersPermission() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::PlayerLobbyPermissionConfigurationNetSerializable>>>;
        }
    }
}

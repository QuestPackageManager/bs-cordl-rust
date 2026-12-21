use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LobbyPlayerPermissionsModel")]
cordl_type! {
    #[il2cpp("", "LobbyPlayerPermissionsModel", feature = "LobbyPlayerPermissionsModel")]
    class LobbyPlayerPermissionsModel: __il::Il2CppObject {
        fields {
            pub _menuRpcManager: __il::Gc<crate::GlobalNamespace::IMenuRpcManager>,
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
            pub _isPartyOwner_k__BackingField: bool,
            pub _hasRecommendBeatmapPermission_k__BackingField: bool,
            pub _hasRecommendModifiersPermission_k__BackingField: bool,
            pub _hasKickVotePermission_k__BackingField: bool,
            pub _hasInvitePermission_k__BackingField: bool,
            pub permissionsChangedEvent: __il::Gc<crate::System::Action>,
        }
        methods {
            inst fn Activate();
            inst fn Deactivate();
            inst fn HandleMenuRpcManagerSetPlayersPermissionConfiguration(userId: __il::Gc<__il::Il2CppString>, playersLobbyPermissionConfiguration: __il::Gc<crate::GlobalNamespace::PlayersLobbyPermissionConfigurationNetSerializable>);
            ctor fn New();
            inst fn SetPlayerPermissions(isPartyOwner: bool, hasRecommendBeatmapPermission: bool, hasRecommendModifiersPermission: bool, hasKickVotePermission: bool, hasInvitePermission: bool);
            inst fn _ctor() = ".ctor";
            inst fn add_permissionsChangedEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_hasInvitePermission() -> bool;
            inst fn get_hasKickVotePermission() -> bool;
            inst fn get_hasRecommendBeatmapPermission() -> bool;
            inst fn get_hasRecommendModifiersPermission() -> bool;
            inst fn get_isPartyOwner() -> bool;
            inst fn remove_permissionsChangedEvent(value: __il::Gc<crate::System::Action>);
            inst fn set_hasInvitePermission(value: bool);
            inst fn set_hasKickVotePermission(value: bool);
            inst fn set_hasRecommendBeatmapPermission(value: bool);
            inst fn set_hasRecommendModifiersPermission(value: bool);
            inst fn set_isPartyOwner(value: bool);
        }
    }
}

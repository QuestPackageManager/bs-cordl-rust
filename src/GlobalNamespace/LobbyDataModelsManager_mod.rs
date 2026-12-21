use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LobbyDataModelsManager")]
cordl_type! {
    #[il2cpp("", "LobbyDataModelsManager", feature = "LobbyDataModelsManager")]
    class LobbyDataModelsManager: __il::Il2CppObject {
        fields {
            pub _lobbyStateDataModel: __il::Gc<crate::GlobalNamespace::ILobbyStateDataModel>,
            pub _lobbyPlayersDataModel: __il::Gc<crate::GlobalNamespace::ILobbyPlayersDataModel>,
            pub _nodePoseSyncStateManager: __il::Gc<crate::GlobalNamespace::INodePoseSyncStateManager>,
            pub _lobbyPlayerPermissionsModel: __il::Gc<crate::GlobalNamespace::LobbyPlayerPermissionsModel>,
            pub _lobbyGameStateController: __il::Gc<crate::GlobalNamespace::ILobbyGameStateControllerBase>,
        }
        methods {
            inst fn Activate();
            inst fn Deactivate();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}

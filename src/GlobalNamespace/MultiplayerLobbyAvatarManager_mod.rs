use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLobbyAvatarManager")]
cordl_type! {
    #[il2cpp("", "MultiplayerLobbyAvatarManager", feature = "MultiplayerLobbyAvatarManager")]
    class MultiplayerLobbyAvatarManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _lobbyStateDataModel: __il::Gc<crate::GlobalNamespace::ILobbyStateDataModel>,
            pub _avatarControllerFactory: __il::Gc<crate::GlobalNamespace::MultiplayerLobbyAvatarController_Factory>,
            pub _innerCircleRadius: f32,
            pub _minOuterCircleRadius: f32,
            pub _playerIdToAvatarMap: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::MultiplayerLobbyAvatarController>>>,
            pub _inProgressDespawnAnimations: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::GlobalNamespace::MultiplayerLobbyAvatarController>>>,
        }
        methods {
            inst fn ActivateMultiplayerLobbyAvatarManager();
            inst fn AddPlayer(connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>);
            inst fn DeactivateMultiplayerLobbyAvatarManager();
            inst fn HandleLobbyStateDataModelPlayerConnected(connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>);
            inst fn HandleLobbyStateDataModelPlayerDisconnected(connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>);
            inst fn Init(innerCircleRadius: f32, minOuterCircleRadius: f32);
            ctor fn New();
            inst fn RemovePlayer(connectedPlayer: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>);
            inst fn RemovePlayerAndDestroy(userId: __il::Gc<__il::Il2CppString>, multiplayerAvatar: __il::Gc<crate::GlobalNamespace::MultiplayerLobbyAvatarController>) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn _ctor() = ".ctor";
        }
    }
}

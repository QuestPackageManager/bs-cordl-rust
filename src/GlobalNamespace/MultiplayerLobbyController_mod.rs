use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLobbyController")]
cordl_type! {
    #[il2cpp("", "MultiplayerLobbyController", feature = "MultiplayerLobbyController")]
    class MultiplayerLobbyController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _innerCircleRadius: f32,
            pub _minOuterCircleRadius: f32,
            pub _multiplayerLobbyAvatarManager: __il::Gc<crate::GlobalNamespace::MultiplayerLobbyAvatarManager>,
            pub _multiplayerLobbyCenterStageManager: __il::Gc<crate::GlobalNamespace::MultiplayerLobbyCenterStageManager>,
            pub _multiplayerLobbyAvatarPlaceManager: __il::Gc<crate::GlobalNamespace::MultiplayerLobbyAvatarPlaceManager>,
            pub _menuEnvironmentManager: __il::Gc<crate::GlobalNamespace::MenuEnvironmentManager>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _optionalAvatarDataSender: __il::Gc<crate::BeatSaber::AvatarCore::OptionalAvatarDataSender>,
            pub _lobbyActivated_k__BackingField: bool,
        }
        methods {
            inst fn ActivateMultiplayerLobby();
            inst fn DeactivateMultiplayerLobby();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_lobbyActivated() -> bool;
            inst fn set_lobbyActivated(value: bool);
        }
    }
}

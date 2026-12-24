use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerConnectedPlayerInstaller")]
cordl_type! {
    #[il2cpp("", "MultiplayerConnectedPlayerInstaller", feature = "MultiplayerConnectedPlayerInstaller")]
    class MultiplayerConnectedPlayerInstaller: crate::Zenject::MonoInstaller, marker = UnityObject {
        fields {
            pub _connectedPlayerAudioTimeSyncControllerPrefab: __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerSongTimeSyncController>,
            pub _connectedPlayerBeatmapObjectEventManagerPrefab: __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerBeatmapObjectEventManager>,
            pub _multiplayerGameNoteControllerPrefab: __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerGameNoteController>,
            pub _multiplayerBurstSliderHeadGameNoteControllerPrefab: __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerGameNoteController>,
            pub _multiplayerBurstSliderGameNoteControllerPrefab: __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerGameNoteController>,
            pub _multiplayerBombNoteControllerPrefab: __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerBombNoteController>,
            pub _multiplayerObstacleControllerPrefab: __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerObstacleController>,
            pub _connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
            pub _localPlayerStartState: crate::GlobalNamespace::MultiplayerPlayerStartState,
            pub _sceneSetupData: __il::Gc<crate::GlobalNamespace::GameplayCoreSceneSetupData>,
            pub _playersSpecificSettingsAtGameStartModel: __il::Gc<crate::GlobalNamespace::PlayersSpecificSettingsAtGameStartModel>,
        }
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}

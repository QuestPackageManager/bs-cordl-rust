use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerScoreRingManager")]
cordl_type! {
    #[il2cpp("", "MultiplayerScoreRingManager", feature = "MultiplayerScoreRingManager")]
    class MultiplayerScoreRingManager: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _delayBetweenScoreUpdates: f32,
            pub _centerDistanceOffset: f32,
            pub _multiplayerController: __il::Gc<crate::GlobalNamespace::MultiplayerController>,
            pub _multiplayerPlayersManager: __il::Gc<crate::GlobalNamespace::MultiplayerPlayersManager>,
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
            pub _spawnCenter: __il::Gc<crate::GlobalNamespace::BeatmapObjectSpawnCenter>,
            pub _layoutProvider: __il::Gc<crate::GlobalNamespace::MultiplayerLayoutProvider>,
            pub _scoreProvider: __il::Gc<crate::GlobalNamespace::MultiplayerScoreProvider>,
            pub _scoreRingItemPool: __il::Gc<crate::GlobalNamespace::MultiplayerScoreRingItem_Pool>,
            pub _scoreRingItems: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::MultiplayerScoreRingItem>>>,
            pub _allActivePlayers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::IConnectedPlayer>>>,
            pub _currentlyScoreUpdateIndex: i32,
            pub _timeSinceLastScoreUpdate: f32,
            pub _firstPlayerItem: __il::Gc<crate::GlobalNamespace::MultiplayerScoreRingItem>,
            pub _spawnCenterDistanceFound: bool,
            pub _playersSpawned: bool,
        }
        methods {
            inst fn AnimateColorsForAllPlayers(nameColor: crate::UnityEngine::Color, scoreColor: crate::UnityEngine::Color, duration: f32, easeType: crate::GlobalNamespace::EaseType);
            inst fn AnimateColorsForPlayer(userId: __il::Gc<__il::Il2CppString>, nameColor: crate::UnityEngine::Color, scoreColor: crate::UnityEngine::Color, duration: f32, easeType: crate::GlobalNamespace::EaseType);
            inst fn GetScoreRingItem(userId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::MultiplayerScoreRingItem>;
            inst fn GetScoreRingItems() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GameObject>>>;
            inst fn HandlePlayerDisconnected(player: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>);
            inst fn HandlePlayerSpawningDidFinish();
            inst fn HandlePlayerStateChanged(player: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>);
            inst fn HandleSpawnCenterDistanceWasFound(spawnCenterDistance: f32);
            inst fn HandleStateChanged(state: crate::GlobalNamespace::MultiplayerController_State);
            ctor fn New();
            inst fn OnDestroy();
            inst fn SetPlayerToFailedState(player: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>);
            inst fn SpawnTexts();
            inst fn Start();
            inst fn TrySpawnTexts();
            inst fn Update();
            inst fn UpdateScore(playerToUpdate: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>);
            inst fn _ctor() = ".ctor";
        }
    }
}

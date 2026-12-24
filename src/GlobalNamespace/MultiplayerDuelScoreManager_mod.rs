use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerDuelScoreManager")]
cordl_type! {
    #[il2cpp("", "MultiplayerDuelScoreManager", feature = "MultiplayerDuelScoreManager")]
    class MultiplayerDuelScoreManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _scoreItem: __il::Gc<crate::GlobalNamespace::MultiplayerScoreItem>,
            pub _delayBetweenScoreUpdates: f32,
            pub _multiplayerController: __il::Gc<crate::GlobalNamespace::MultiplayerController>,
            pub _scoreProvider: __il::Gc<crate::GlobalNamespace::MultiplayerScoreProvider>,
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
            pub _opponentPlayer: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>,
            pub _timeSinceLastScoreUpdate: f32,
        }
        methods {
            inst fn EnsureOpponentAssigned() -> bool;
            inst fn GetOpponentPlayer() -> __il::Gc<crate::GlobalNamespace::IConnectedPlayer>;
            inst fn HandleStateChanged(newState: crate::GlobalNamespace::MultiplayerController_State);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn Update();
            inst fn UpdateScoreAndName();
            inst fn _ctor() = ".ctor";
        }
    }
}

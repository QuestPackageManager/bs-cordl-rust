use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerOtherPlayersScoreDiffTextManager")]
cordl_type! {
    #[il2cpp("", "MultiplayerOtherPlayersScoreDiffTextManager", feature = "MultiplayerOtherPlayersScoreDiffTextManager")]
    class MultiplayerOtherPlayersScoreDiffTextManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _multiplayerController: __il::Gc<crate::GlobalNamespace::MultiplayerController>,
            pub _playersManager: __il::Gc<crate::GlobalNamespace::MultiplayerPlayersManager>,
            pub _scoreProvider: __il::Gc<crate::GlobalNamespace::MultiplayerScoreProvider>,
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
            pub _layoutProvider: __il::Gc<crate::GlobalNamespace::MultiplayerLayoutProvider>,
            pub _initData: __il::Gc<crate::GlobalNamespace::CoreGameHUDController_InitData>,
            pub _timeToNextUpdate: f32,
        }
        consts {
            kUpdateInterval: f32 = 0.5f32;
        }
        methods {
            inst fn HandleStateChanged(newState: crate::GlobalNamespace::MultiplayerController_State);
            inst fn HideAll();
            inst fn InitLeftRightPositions();
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}

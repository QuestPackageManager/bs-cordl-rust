use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLocalPlayerScoreDiffTextManager")]
cordl_type! {
    #[il2cpp("", "MultiplayerLocalPlayerScoreDiffTextManager", feature = "MultiplayerLocalPlayerScoreDiffTextManager")]
    class MultiplayerLocalPlayerScoreDiffTextManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _scoreDiffText: __il::Gc<crate::GlobalNamespace::MultiplayerScoreDiffText>,
            pub _multiplayerController: __il::Gc<crate::GlobalNamespace::MultiplayerController>,
            pub _scoreProvider: __il::Gc<crate::GlobalNamespace::MultiplayerScoreProvider>,
            pub _hudInitData: __il::Gc<crate::GlobalNamespace::CoreGameHUDController_InitData>,
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
            pub _timeToNextUpdate: f32,
            pub _wasLocalPlayerLeader: crate::System::Nullable_1<bool>,
        }
        consts {
            kUpdateInterval: f32 = 0.5f32;
        }
        methods {
            inst fn HandleStateChanged(newState: crate::GlobalNamespace::MultiplayerController_State);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerConnectedPlayerFacade")]
cordl_type! {
    #[il2cpp("", "MultiplayerConnectedPlayerFacade", feature = "MultiplayerConnectedPlayerFacade")]
    class MultiplayerConnectedPlayerFacade: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _outroAnimator: __il::Gc<crate::UnityEngine::GameObject>,
            pub _bigAvatarAnimator: __il::Gc<crate::GlobalNamespace::MultiplayerBigAvatarAnimator>,
            pub _bigAvatarDisappearDuration: f32,
            pub _bigAvatarDisappearEasing: crate::GlobalNamespace::EaseType,
            pub _songTimeSyncController: __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerSongTimeSyncController>,
            pub _introAnimator: __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerIntroAnimator>,
            pub _beatmapObjectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>,
            pub _scoreDiffText: __il::Gc<crate::GlobalNamespace::MultiplayerScoreDiffText>,
            pub _beatmapObjectEventManager: __il::Gc<crate::GlobalNamespace::IConnectedPlayerBeatmapObjectEventManager>,
        }
        types {
            #[cfg(feature = "MultiplayerConnectedPlayerFacade+Factory")]
            pub Factory = crate::GlobalNamespace::MultiplayerConnectedPlayerFacade_Factory;
        }
        methods {
            inst fn HideBigAvatar();
            ctor fn New();
            inst fn PauseSpawning();
            inst fn ResumeSpawning();
            inst fn SetSongStartSyncTime(songStartSyncTime: i64);
            inst fn __ForceStopSong();
            inst fn __GetPlayerAvatar() -> __il::Gc<crate::BeatSaber::AvatarCore::Avatar>;
            inst fn _ctor() = ".ctor";
            inst fn get_introAnimator() -> __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerIntroAnimator>;
            inst fn get_outroAnimator() -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn get_scoreDiffText() -> __il::Gc<crate::GlobalNamespace::MultiplayerScoreDiffText>;
        }
    }
}
#[cfg(feature = "cordl_class_MultiplayerConnectedPlayerFacade+Factory")]
cordl_type! {
    #[il2cpp("", "MultiplayerConnectedPlayerFacade/Factory", feature = "MultiplayerConnectedPlayerFacade+Factory")]
    class MultiplayerConnectedPlayerFacade_Factory: crate::Zenject::PlaceholderFactory_3<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>, crate::GlobalNamespace::MultiplayerPlayerStartState, __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerFacade>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}

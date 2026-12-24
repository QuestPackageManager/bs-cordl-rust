use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLocalActiveLevelFailController")]
cordl_type! {
    #[il2cpp("", "MultiplayerLocalActiveLevelFailController", feature = "MultiplayerLocalActiveLevelFailController")]
    class MultiplayerLocalActiveLevelFailController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _levelFailedTextEffect: __il::Gc<crate::GlobalNamespace::LevelFailedTextEffect>,
            pub _levelEndActionsPublisher: __il::Gc<crate::GlobalNamespace::IMultiplayerLevelEndActionsPublisher>,
            pub _beatmapObjectSpawnController: __il::Gc<crate::GlobalNamespace::BeatmapObjectSpawnController>,
            pub _gameSongController: __il::Gc<crate::GlobalNamespace::GameSongController>,
            pub _beatmapObjectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>,
            pub _multiplayerPlayersManager: __il::Gc<crate::GlobalNamespace::MultiplayerPlayersManager>,
        }
        methods {
            inst fn HandlePlayerDidFinish(levelCompletionResults: __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn PlayerFailedCoroutine() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerOutroAnimationController")]
cordl_type! {
    #[il2cpp("", "MultiplayerOutroAnimationController", feature = "MultiplayerOutroAnimationController")]
    class MultiplayerOutroAnimationController: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _outroPlayableDirector: __il::Gc<crate::UnityEngine::Playables::PlayableDirector>,
            pub _localPlayerTrackName: __il::Gc<__il::Il2CppString>,
            pub _playerTimelineTrackNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _ringTimelineTrackNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _localPlayerTimelinePropertyName: crate::UnityEngine::PropertyName,
            pub _playerTimelinePropertyNames: __il::Gc<__il::Il2CppArray<crate::UnityEngine::PropertyName>>,
            pub _resultsTimelineTrackNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _resultsTimelinePropertyNames: __il::Gc<__il::Il2CppArray<crate::UnityEngine::PropertyName>>,
            pub _badgeStartTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _badgeMidTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _badgeTimelineTrackNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _badgeTimelinePropertyNames: __il::Gc<__il::Il2CppArray<crate::UnityEngine::PropertyName>>,
            pub _songPreviewTrackName: __il::Gc<__il::Il2CppString>,
            pub _resultsMocksActivationTrack: __il::Gc<__il::Il2CppString>,
            pub _multiplayerScoreRingManager: __il::Gc<crate::GlobalNamespace::MultiplayerScoreRingManager>,
            pub _multiplayerResultsPyramidView: __il::Gc<crate::GlobalNamespace::MultiplayerResultsPyramidView>,
            pub _multiplayerPlayersManager: __il::Gc<crate::GlobalNamespace::MultiplayerPlayersManager>,
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
            pub _sceneSetupData: __il::Gc<crate::GlobalNamespace::GameplayCoreSceneSetupData>,
            pub _layoutProvider: __il::Gc<crate::GlobalNamespace::MultiplayerLayoutProvider>,
            pub _onCompleted: __il::Gc<crate::System::Action>,
        }
        methods {
            inst fn AnimateOutro(multiplayerResultsData: __il::Gc<crate::GlobalNamespace::MultiplayerResultsData>, onCompleted: __il::Gc<crate::System::Action>);
            inst fn BindOutroTimeline();
            inst fn BindRingsAndAudio(rings: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GameObject>>>, isMock: bool, isDuel: bool, resultsMocks: __il::Gc<crate::UnityEngine::GameObject>);
            inst fn Completed();
            inst fn HandlePlayerSpawningDidFinish();
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}

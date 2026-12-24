use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerIntroAnimationController")]
cordl_type! {
    #[il2cpp("", "MultiplayerIntroAnimationController", feature = "MultiplayerIntroAnimationController")]
    class MultiplayerIntroAnimationController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _introPlayableDirector: __il::Gc<crate::UnityEngine::Playables::PlayableDirector>,
            pub _playerTimelineTrackNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _ringTimelineTrackNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _playerTimelinePropertyNames: __il::Gc<__il::Il2CppArray<crate::UnityEngine::PropertyName>>,
            pub _localPlayerTrackName: __il::Gc<__il::Il2CppString>,
            pub _localPlayerRingTrackName: __il::Gc<__il::Il2CppString>,
            pub _localPlayerTimelinePropertyName: crate::UnityEngine::PropertyName,
            pub _firstConnectedPlayerStart: f32,
            pub _spawnDuration: f32,
            pub _endMarkerName: __il::Gc<__il::Il2CppString>,
            pub _scoreRingManager: __il::Gc<crate::GlobalNamespace::MultiplayerScoreRingManager>,
            pub _multiplayerPlayersManager: __il::Gc<crate::GlobalNamespace::MultiplayerPlayersManager>,
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
            pub _layoutProvider: __il::Gc<crate::GlobalNamespace::MultiplayerLayoutProvider>,
            pub _onCompleted: __il::Gc<crate::System::Action>,
            pub _introDuration: i64,
            pub _bindingFinished: bool,
        }
        methods {
            inst fn BindRingsAndSetTiming(connectedPlayersCount: i32, connectedRings: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GameObject>>>, localRing: __il::Gc<crate::UnityEngine::GameObject>);
            inst fn BindTimeline();
            inst fn CalculatePlayerIndexSequence(allActivePlayer: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::IConnectedPlayer>>>) -> __il::Gc<crate::System::Collections::Generic::Queue_1<i32>>;
            inst fn Completed();
            inst fn GetFullIntroAnimationTime() -> i64;
            ctor fn New();
            inst fn OnValidate();
            inst fn PlayIntroAnimation(maxDesiredIntroAnimationDuration: f32, onCompleted: __il::Gc<crate::System::Action>);
            inst fn SetBeforeIntroValue();
            inst fn TransitionToAfterIntroAnimationState();
            inst fn _ctor() = ".ctor";
        }
    }
}

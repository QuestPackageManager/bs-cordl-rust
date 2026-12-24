use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerSpectatorController")]
cordl_type! {
    #[il2cpp("", "MultiplayerSpectatorController", feature = "MultiplayerSpectatorController")]
    class MultiplayerSpectatorController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _spotManager: __il::Gc<crate::GlobalNamespace::MultiplayerSpectatingSpotManager>,
            pub _songController: __il::Gc<crate::GlobalNamespace::MultiplayerLocalInactivePlayerSongSyncController>,
            pub _multiplayerController: __il::Gc<crate::GlobalNamespace::MultiplayerController>,
            pub _fadeInOutController: __il::Gc<crate::GlobalNamespace::FadeInOutController>,
            pub spectatingSpotDidChangeEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IMultiplayerSpectatingSpot>>>,
            pub _transform: __il::Gc<crate::UnityEngine::Transform>,
            pub _currentSpot: __il::Gc<crate::GlobalNamespace::IMultiplayerSpectatingSpot>,
        }
        methods {
            inst fn Awake();
            inst fn HandleStateChanged(state: crate::GlobalNamespace::MultiplayerController_State);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn SwitchToDefaultSpot();
            inst fn SwitchToDefaultSpotCoroutine() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn SwitchToDefaultSpotWithFadeCoroutine() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn SwitchToNext();
            inst fn SwitchToPrev();
            inst fn SwitchToSpectatingSpot(spectatingSpot: __il::Gc<crate::GlobalNamespace::IMultiplayerSpectatingSpot>);
            inst fn _ctor() = ".ctor";
            inst fn add_spectatingSpotDidChangeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IMultiplayerSpectatingSpot>>>);
            inst fn get_currentSpot() -> __il::Gc<crate::GlobalNamespace::IMultiplayerSpectatingSpot>;
            inst fn remove_spectatingSpotDidChangeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IMultiplayerSpectatingSpot>>>);
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerConnectedPlayerSpectatingSpot")]
cordl_type! {
    #[il2cpp("", "MultiplayerConnectedPlayerSpectatingSpot", feature = "MultiplayerConnectedPlayerSpectatingSpot")]
    class MultiplayerConnectedPlayerSpectatingSpot: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IMultiplayerSpectatingSpot,
        }
        fields {
            pub _connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
            pub _spectatingSpotManager: __il::Gc<crate::GlobalNamespace::MultiplayerSpectatingSpotManager>,
            pub hasBeenRemovedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IMultiplayerSpectatingSpot>>>,
            pub isObservedChangedEvent: __il::Gc<crate::System::Action_1<bool>>,
            pub _observable_k__BackingField: __il::Gc<crate::GlobalNamespace::IMultiplayerObservable>,
            pub _playerFailed: bool,
        }
        methods {
            inst fn HandlePlayerDisconnected(connectedPlayer: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>);
            inst fn HandlePlayerStateChanged(connectedPlayer: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>);
            inst fn IMultiplayerSpectatingSpot_get_transform() -> __il::Gc<crate::UnityEngine::Transform> = "IMultiplayerSpectatingSpot.get_transform";
            ctor fn New();
            inst fn OnDestroy();
            inst fn ReloadBasedOnPlayerCurrentState(connectedPlayer: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>);
            inst fn SetIsObserved(isObserved: bool);
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn add_hasBeenRemovedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IMultiplayerSpectatingSpot>>>);
            inst fn add_isObservedChangedEvent(value: __il::Gc<crate::System::Action_1<bool>>);
            inst fn get_isMain() -> bool;
            inst fn get_observable() -> __il::Gc<crate::GlobalNamespace::IMultiplayerObservable>;
            inst fn get_spotName() -> __il::Gc<__il::Il2CppString>;
            inst fn remove_hasBeenRemovedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IMultiplayerSpectatingSpot>>>);
            inst fn remove_isObservedChangedEvent(value: __il::Gc<crate::System::Action_1<bool>>);
            inst fn set_observable(value: __il::Gc<crate::GlobalNamespace::IMultiplayerObservable>);
        }
    }
}

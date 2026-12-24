use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerEnvironmentSpectatingSpot")]
cordl_type! {
    #[il2cpp("", "MultiplayerEnvironmentSpectatingSpot", feature = "MultiplayerEnvironmentSpectatingSpot")]
    class MultiplayerEnvironmentSpectatingSpot: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IMultiplayerSpectatingSpot,
        }
        fields {
            pub _preferredSpectatingSpot: bool,
            pub _displaySpotNumber: bool,
            pub _spotNumber: i32,
            pub _spectatingSpotManager: __il::Gc<crate::GlobalNamespace::MultiplayerSpectatingSpotManager>,
            pub _activePlayersTimeOffsetAverage: __il::Gc<crate::GlobalNamespace::MultiplayerActivePlayersTimeOffsetAverage>,
            pub hasBeenRemovedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IMultiplayerSpectatingSpot>>>,
        }
        methods {
            inst fn IMultiplayerSpectatingSpot_get_transform() -> __il::Gc<crate::UnityEngine::Transform> = "IMultiplayerSpectatingSpot.get_transform";
            ctor fn New();
            inst fn OnDisable();
            inst fn SetIsObserved(isObserved: bool);
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn add_hasBeenRemovedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IMultiplayerSpectatingSpot>>>);
            inst fn get_isMain() -> bool;
            inst fn get_observable() -> __il::Gc<crate::GlobalNamespace::IMultiplayerObservable>;
            inst fn get_spotName() -> __il::Gc<__il::Il2CppString>;
            inst fn remove_hasBeenRemovedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IMultiplayerSpectatingSpot>>>);
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLobbyAvatarPlaceManager")]
cordl_type! {
    #[il2cpp("", "MultiplayerLobbyAvatarPlaceManager", feature = "MultiplayerLobbyAvatarPlaceManager")]
    class MultiplayerLobbyAvatarPlaceManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _lobbyStateDataModel: __il::Gc<crate::GlobalNamespace::ILobbyStateDataModel>,
            pub _avatarPlacesPool: __il::Gc<crate::GlobalNamespace::MultiplayerLobbyAvatarPlace_Pool>,
            pub _allPlaces: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::MultiplayerLobbyAvatarPlace>>>,
            pub _innerCircleRadius: f32,
            pub _minOuterCircleRadius: f32,
        }
        methods {
            inst fn Activate(innerCircleRadius: f32, minOuterCircleRadius: f32);
            inst fn Deactivate();
            inst fn DespawnAllPlaces();
            ctor fn New();
            inst fn OnDestroy();
            inst fn SpawnAllPlaces();
            inst fn _ctor() = ".ctor";
        }
    }
}

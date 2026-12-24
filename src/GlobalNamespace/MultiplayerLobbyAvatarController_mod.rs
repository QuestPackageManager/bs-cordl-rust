use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLobbyAvatarController")]
cordl_type! {
    #[il2cpp("", "MultiplayerLobbyAvatarController", feature = "MultiplayerLobbyAvatarController")]
    class MultiplayerLobbyAvatarController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _spawnEffect: __il::Gc<crate::UnityEngine::Playables::PlayableDirector>,
            pub _despawnVFXController: __il::Gc<crate::GlobalNamespace::VFXController>,
            pub _spawnAvatarDelay: f32,
            pub _despawnAvatarDelay: f32,
            pub _destroyAvatarDelay: f32,
            pub _visualObjects: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GameObject>>>,
        }
        types {
            #[cfg(feature = "MultiplayerLobbyAvatarController+Factory")]
            pub Factory = crate::GlobalNamespace::MultiplayerLobbyAvatarController_Factory;
        }
        methods {
            inst fn ActivateVisualObjects(on: bool);
            inst fn DespawnAnimationCoroutine() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn DestroySelf();
            ctor fn New();
            inst fn ShowDespawnAnimationAndDestroy() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn ShowSpawnAnimation(position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion);
            inst fn SpawnAnimationCoroutine() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MultiplayerLobbyAvatarController+Factory")]
cordl_type! {
    #[il2cpp("", "MultiplayerLobbyAvatarController/Factory", feature = "MultiplayerLobbyAvatarController+Factory")]
    class MultiplayerLobbyAvatarController_Factory: crate::Zenject::PlaceholderFactory_2<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>, __il::Gc<crate::GlobalNamespace::MultiplayerLobbyAvatarController>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}

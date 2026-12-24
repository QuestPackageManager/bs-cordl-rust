use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLobbyAvatarPlace")]
cordl_type! {
    #[il2cpp("", "MultiplayerLobbyAvatarPlace", feature = "MultiplayerLobbyAvatarPlace")]
    class MultiplayerLobbyAvatarPlace: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        types {
            #[cfg(feature = "MultiplayerLobbyAvatarPlace+Pool")]
            pub Pool = crate::GlobalNamespace::MultiplayerLobbyAvatarPlace_Pool;
        }
        methods {
            ctor fn New();
            inst fn SetPositionAndRotation(worldPos: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MultiplayerLobbyAvatarPlace+Pool")]
cordl_type! {
    #[il2cpp("", "MultiplayerLobbyAvatarPlace/Pool", feature = "MultiplayerLobbyAvatarPlace+Pool")]
    class MultiplayerLobbyAvatarPlace_Pool: crate::Zenject::MonoMemoryPool_1<__il::Gc<crate::GlobalNamespace::MultiplayerLobbyAvatarPlace>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}

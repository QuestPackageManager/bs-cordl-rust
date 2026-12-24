use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerConnectedPlayerEffectsSpawner")]
cordl_type! {
    #[il2cpp("", "MultiplayerConnectedPlayerEffectsSpawner", feature = "MultiplayerConnectedPlayerEffectsSpawner")]
    class MultiplayerConnectedPlayerEffectsSpawner: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _noteDebrisSpawner: __il::Gc<crate::GlobalNamespace::NoteDebrisSpawner>,
            pub _bombExplosionEffect: __il::Gc<crate::GlobalNamespace::BombExplosionEffect>,
            pub _beatmapObjectEventManager: __il::Gc<crate::GlobalNamespace::IConnectedPlayerBeatmapObjectEventManager>,
        }
        methods {
            inst fn HandleBeatmapObjectEventManagerConnectedPlayerBeatmapObjectWasCut(noteCutInfo: __il::Gc<crate::GlobalNamespace::NoteCutInfoNetSerializable>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}

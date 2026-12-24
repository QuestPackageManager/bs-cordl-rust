use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OffsetByBeatmapObjectSpawnCenter")]
cordl_type! {
    #[il2cpp("", "OffsetByBeatmapObjectSpawnCenter", feature = "OffsetByBeatmapObjectSpawnCenter")]
    class OffsetByBeatmapObjectSpawnCenter: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _spawnCenter: __il::Gc<crate::GlobalNamespace::BeatmapObjectSpawnCenter>,
        }
        methods {
            inst fn HandleSpawnCenterDistanceWasFound(distance: f32);
            ctor fn New();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}

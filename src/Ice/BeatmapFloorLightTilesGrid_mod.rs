use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Ice+BeatmapFloorLightTilesGrid")]
cordl_type! {
    #[il2cpp("Ice", "BeatmapFloorLightTilesGrid", feature = "Ice+BeatmapFloorLightTilesGrid")]
    class BeatmapFloorLightTilesGrid: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _numberOfRows: i32,
            pub _tileWidth: f32,
            pub _tileHeight: f32,
            pub _floorLightTilesGrid: __il::Gc<crate::Ice::FloorLightTilesGrid>,
            pub _beatmapObjectSpawnController: __il::Gc<crate::GlobalNamespace::BeatmapObjectSpawnController>,
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}

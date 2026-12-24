use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Ice+FloorLightTilesGrid")]
cordl_type! {
    #[il2cpp("Ice", "FloorLightTilesGrid", feature = "Ice+FloorLightTilesGrid")]
    class FloorLightTilesGrid: crate::GlobalNamespace::AbstractPoolContainer, marker = UnityObject {
        fields {
            pub _floorLightTileMemoryPool: __il::Gc<crate::Ice::FloorLightTile_Pool>,
            pub _floorLightTileMemoryPoolContainer: __il::Gc<crate::GlobalNamespace::MemoryPoolContainer_1<__il::Gc<crate::Ice::FloorLightTile>>>,
            pub _grid: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<__il::Gc<crate::Ice::FloorLightTile>>>>>,
            pub _tileWidth: f32,
            pub _tileHeight: f32,
            pub _anchorPoint: crate::UnityEngine::Vector3,
            pub _ySize: i32,
        }
        methods {
            virtual(4) fn DespawnAll();
            inst fn DespawnTile(floorLightTile: __il::Gc<crate::Ice::FloorLightTile>);
            inst fn HandleFloorLightTileDidFinish(floorLightTile: __il::Gc<crate::Ice::FloorLightTile>);
            inst fn HighlightTile(x: i32, y: i32, fadeInDuration: f32, fadeOutDuration: f32, color: crate::UnityEngine::Color);
            inst fn Init(anchorPoint: crate::UnityEngine::Vector3, xSize: i32, ySize: i32, tileWidth: f32, tileHeight: f32);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_ySize() -> i32;
        }
    }
}

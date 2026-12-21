use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TerrainUtils+TerrainMap")]
cordl_type! {
    #[il2cpp("UnityEngine.TerrainUtils", "TerrainMap", feature = "UnityEngine+TerrainUtils+TerrainMap")]
    class TerrainMap: __il::Il2CppObject {
        fields {
            pub m_patchSize: crate::UnityEngine::Vector3,
            pub m_errorCode: crate::UnityEngine::TerrainUtils::TerrainMapStatusCode,
            pub m_terrainTiles: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::TerrainUtils::TerrainTileCoord, __il::Gc<crate::UnityEngine::Terrain>>>,
        }
        methods {
            inst fn AddTerrainInternal(x: i32, z: i32, terrain: __il::Gc<crate::UnityEngine::Terrain>);
            static fn CreateFromPlacement_Terrain_Predicate_1__cordl_bool0(originTerrain: __il::Gc<crate::UnityEngine::Terrain>, filter: __il::Gc<crate::System::Predicate_1<__il::Gc<crate::UnityEngine::Terrain>>>, fullValidation: bool) -> __il::Gc<crate::UnityEngine::TerrainUtils::TerrainMap> = "CreateFromPlacement";
            static fn CreateFromPlacement_Vector2_Vector2_Predicate_1__cordl_bool1(gridOrigin: crate::UnityEngine::Vector2, gridSize: crate::UnityEngine::Vector2, filter: __il::Gc<crate::System::Predicate_1<__il::Gc<crate::UnityEngine::Terrain>>>, fullValidation: bool) -> __il::Gc<crate::UnityEngine::TerrainUtils::TerrainMap> = "CreateFromPlacement";
            inst fn GetTerrain(tileX: i32, tileZ: i32) -> __il::Gc<crate::UnityEngine::Terrain>;
            ctor fn New();
            inst fn TryToAddTerrain(tileX: i32, tileZ: i32, terrain: __il::Gc<crate::UnityEngine::Terrain>) -> bool;
            inst fn Validate() -> crate::UnityEngine::TerrainUtils::TerrainMapStatusCode;
            inst fn ValidateTerrain(tileX: i32, tileZ: i32);
            inst fn _ctor() = ".ctor";
            inst fn get_terrainTiles() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::TerrainUtils::TerrainTileCoord, __il::Gc<crate::UnityEngine::Terrain>>>;
        }
    }
}

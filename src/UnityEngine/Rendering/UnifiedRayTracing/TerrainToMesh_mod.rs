use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+TerrainToMesh")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "TerrainToMesh", feature = "UnityEngine+Rendering+UnifiedRayTracing+TerrainToMesh")]
    class TerrainToMesh: __il::Il2CppObject {
        methods {
            static fn ConvertAsync_Terrain0(terrain: __il::Gc<crate::UnityEngine::Terrain>) -> crate::UnityEngine::Rendering::UnifiedRayTracing::AsyncTerrainToMeshRequest = "ConvertAsync";
            static fn ConvertAsync_i32_i32_Il2CppArray_Vector3_i32_i32_Il2CppArray1(heightmapWidth: i32, heightmapHeight: i32, heightmapData: __il::Gc<__il::Il2CppArray<i16>>, heightmapScale: crate::UnityEngine::Vector3, holeWidth: i32, holeHeight: i32, holedata: __il::Gc<__il::Il2CppArray<u8>>) -> crate::UnityEngine::Rendering::UnifiedRayTracing::AsyncTerrainToMeshRequest = "ConvertAsync";
            static fn Convert_Terrain0(terrain: __il::Gc<crate::UnityEngine::Terrain>) -> __il::Gc<crate::UnityEngine::Mesh> = "Convert";
            static fn Convert_i32_i32_Il2CppArray_Vector3_i32_i32_Il2CppArray1(heightmapWidth: i32, heightmapHeight: i32, heightmapData: __il::Gc<__il::Il2CppArray<i16>>, heightmapScale: crate::UnityEngine::Vector3, holeWidth: i32, holeHeight: i32, holedata: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::UnityEngine::Mesh> = "Convert";
            static fn MakeAsyncTerrainToMeshRequest(width: i32, height: i32, heightmapScale: crate::UnityEngine::Vector3, heightmap: __il::Gc<__il::RankedArray<f32, 2>>, holes: __il::Gc<__il::RankedArray<bool, 2>>) -> crate::UnityEngine::Rendering::UnifiedRayTracing::AsyncTerrainToMeshRequest;
        }
    }
}

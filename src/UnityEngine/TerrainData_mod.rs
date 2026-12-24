use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TerrainData")]
cordl_type! {
    #[il2cpp("UnityEngine", "TerrainData", feature = "UnityEngine+TerrainData")]
    class TerrainData: crate::UnityEngine::Object, marker = UnityObject {
        types {
            #[cfg(feature = "UnityEngine+TerrainData+BoundaryValueType")]
            pub BoundaryValueType = crate::UnityEngine::TerrainData_BoundaryValueType;
        }
        methods {
            inst fn GetAlphamapResolutionInternal() -> f32;
            static fn GetAlphamapResolutionInternal_Injected(_unity_self: crate::System::IntPtr) -> f32;
            static fn GetBoundaryValue(_cordl_type: crate::UnityEngine::TerrainData_BoundaryValueType) -> i32;
            inst fn GetHeights(xBase: i32, yBase: i32, width: i32, height: i32) -> __il::Gc<__il::RankedArray<f32, 2>>;
            inst fn GetHoles(xBase: i32, yBase: i32, width: i32, height: i32) -> __il::Gc<__il::RankedArray<bool, 2>>;
            inst fn Internal_GetHeights(xBase: i32, yBase: i32, width: i32, height: i32) -> __il::Gc<__il::RankedArray<f32, 2>>;
            static fn Internal_GetHeights_Injected(_unity_self: crate::System::IntPtr, xBase: i32, yBase: i32, width: i32, height: i32) -> __il::Gc<__il::RankedArray<f32, 2>>;
            inst fn Internal_GetHoles(xBase: i32, yBase: i32, width: i32, height: i32) -> __il::Gc<__il::RankedArray<bool, 2>>;
            static fn Internal_GetHoles_Injected(_unity_self: crate::System::IntPtr, xBase: i32, yBase: i32, width: i32, height: i32) -> __il::Gc<__il::RankedArray<bool, 2>>;
            inst fn Internal_GetTreeInstances() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::TreeInstance>>;
            static fn Internal_GetTreeInstances_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>);
            inst fn get_bounds() -> crate::UnityEngine::Bounds;
            static fn get_bounds_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bounds>);
            inst fn get_heightmapResolution() -> i32;
            inst fn get_heightmapScale() -> crate::UnityEngine::Vector3;
            static fn get_heightmapScale_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn get_heightmapTexture() -> __il::Gc<crate::UnityEngine::RenderTexture>;
            static fn get_heightmapTexture_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn get_holesResolution() -> i32;
            inst fn get_internalHeightmapResolution() -> i32;
            static fn get_internalHeightmapResolution_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_size() -> crate::UnityEngine::Vector3;
            static fn get_size_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn get_treeInstances() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::TreeInstance>>;
            inst fn get_treePrototypes() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::TreePrototype>>>;
            static fn get_treePrototypes_Injected(_unity_self: crate::System::IntPtr) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::TreePrototype>>>;
            inst fn get_users() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Terrain>>>;
            static fn get_users_Injected(_unity_self: crate::System::IntPtr) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Terrain>>>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+TerrainData+BoundaryValueType")]
cordl_type! {
    #[il2cpp("UnityEngine", "TerrainData/BoundaryValueType")]
    enum TerrainData_BoundaryValueType: i32 {
        MaxAlphamapRes = 6i32,
        MaxBaseMapRes = 8i32,
        MaxCoveragePerRes = 4i32,
        MaxDetailPatchCount = 3i32,
        MaxDetailResPerPatch = 2i32,
        MaxHeightmapRes = 0i32,
        MinAlphamapRes = 5i32,
        MinBaseMapRes = 7i32,
        MinDetailResPerPatch = 1i32,
    }
}

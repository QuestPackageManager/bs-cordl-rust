use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TerrainData")]
cordl_type! {
    #[il2cpp("UnityEngine", "TerrainData", feature = "UnityEngine+TerrainData")]
    class TerrainData: crate::UnityEngine::Object {
        types {
            #[cfg(feature = "UnityEngine+TerrainData+BoundaryValueType")]
            pub BoundaryValueType = crate::UnityEngine::TerrainData_BoundaryValueType;
        }
        methods {
            inst fn GetAlphamapResolutionInternal() -> f32;
            static fn GetAlphamapResolutionInternal_Injected(_unity_self: crate::System::IntPtr) -> f32;
            static fn GetBoundaryValue(_cordl_type: crate::UnityEngine::TerrainData_BoundaryValueType) -> i32;
            inst fn get_size() -> crate::UnityEngine::Vector3;
            static fn get_size_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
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

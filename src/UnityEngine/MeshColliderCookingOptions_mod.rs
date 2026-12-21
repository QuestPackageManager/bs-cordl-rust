use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+MeshColliderCookingOptions")]
cordl_type! {
    #[il2cpp("UnityEngine", "MeshColliderCookingOptions")]
    enum MeshColliderCookingOptions: i32 {
        CookForFasterSimulation = 2i32,
        EnableMeshCleaning = 4i32,
        InflateConvexMesh = 1i32,
        None = 0i32,
        UseFastMidphase = 16i32,
        WeldColocatedVertices = 8i32,
    }
}

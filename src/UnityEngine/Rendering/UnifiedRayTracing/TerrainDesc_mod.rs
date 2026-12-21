use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+TerrainDesc")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "TerrainDesc", feature = "UnityEngine+Rendering+UnifiedRayTracing+TerrainDesc")]
    struct TerrainDesc {
        fields {
            pub terrain: __il::Gc<crate::UnityEngine::Terrain>,
            pub localToWorldMatrix: crate::UnityEngine::Matrix4x4,
            pub mask: u32,
            pub renderingLayerMask: u32,
            pub materialID: u32,
            pub enableTriangleCulling: bool,
            pub frontTriangleCounterClockwise: bool,
        }
        methods {
            inst fn _ctor(terrain: __il::Gc<crate::UnityEngine::Terrain>) = ".ctor";
        }
    }
}

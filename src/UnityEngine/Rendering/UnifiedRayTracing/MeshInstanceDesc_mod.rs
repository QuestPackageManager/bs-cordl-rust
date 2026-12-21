use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+MeshInstanceDesc")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "MeshInstanceDesc", feature = "UnityEngine+Rendering+UnifiedRayTracing+MeshInstanceDesc")]
    struct MeshInstanceDesc {
        fields {
            pub mesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub subMeshIndex: i32,
            pub localToWorldMatrix: crate::UnityEngine::Matrix4x4,
            pub mask: u32,
            pub instanceID: u32,
            pub enableTriangleCulling: bool,
            pub frontTriangleCounterClockwise: bool,
            pub opaqueGeometry: bool,
        }
        methods {
            inst fn _ctor(mesh: __il::Gc<crate::UnityEngine::Mesh>, subMeshIndex: i32) = ".ctor";
        }
    }
}

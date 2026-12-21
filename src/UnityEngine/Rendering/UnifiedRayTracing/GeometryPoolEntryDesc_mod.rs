use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+GeometryPoolEntryDesc")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "GeometryPoolEntryDesc", feature = "UnityEngine+Rendering+UnifiedRayTracing+GeometryPoolEntryDesc")]
    struct GeometryPoolEntryDesc {
        fields {
            pub mesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub submeshData: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPoolSubmeshData>>,
        }
    }
}

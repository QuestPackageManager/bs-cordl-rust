use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+AABB")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "AABB", feature = "UnityEngine+Rendering+AABB")]
    struct AABB {
        fields {
            pub center: crate::Unity::Mathematics::float3,
            pub extents: crate::Unity::Mathematics::float3,
        }
        methods {
            static fn RotateExtents(extents: crate::Unity::Mathematics::float3, m0: crate::Unity::Mathematics::float3, m1: crate::Unity::Mathematics::float3, m2: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::float3;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn Transform(transform: crate::Unity::Mathematics::float4x4, localBounds: crate::UnityEngine::Rendering::AABB) -> crate::UnityEngine::Rendering::AABB;
            inst fn get_max() -> crate::Unity::Mathematics::float3;
            inst fn get_min() -> crate::Unity::Mathematics::float3;
        }
    }
}

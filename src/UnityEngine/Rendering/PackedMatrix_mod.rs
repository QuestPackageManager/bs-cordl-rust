use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+PackedMatrix")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "PackedMatrix", feature = "UnityEngine+Rendering+PackedMatrix")]
    struct PackedMatrix {
        fields {
            pub packed0: crate::Unity::Mathematics::float4,
            pub packed1: crate::Unity::Mathematics::float4,
            pub packed2: crate::Unity::Mathematics::float4,
        }
        methods {
            static fn FromFloat4x4(m: __il::ByRef<crate::Unity::Mathematics::float4x4>) -> crate::UnityEngine::Rendering::PackedMatrix;
            static fn FromMatrix4x4(m: __il::ByRef<crate::UnityEngine::Matrix4x4>) -> crate::UnityEngine::Rendering::PackedMatrix;
        }
    }
}

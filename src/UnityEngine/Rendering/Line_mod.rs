use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Line")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "Line", feature = "UnityEngine+Rendering+Line")]
    struct Line {
        fields {
            pub m: crate::Unity::Mathematics::float3,
            pub t: crate::Unity::Mathematics::float3,
        }
        methods {
            static fn LineOfPlaneIntersectingPlane(a: crate::Unity::Mathematics::float4, b: crate::Unity::Mathematics::float4) -> crate::UnityEngine::Rendering::Line;
            static fn PlaneContainingLineAndPoint(a: crate::UnityEngine::Rendering::Line, b: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::float4;
            static fn PlaneContainingLineWithNormalPerpendicularToVector(a: crate::UnityEngine::Rendering::Line, b: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::float4;
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Mathematics+Geometry+Math")]
cordl_type! {
    #[il2cpp("Unity.Mathematics.Geometry", "Math", feature = "Unity+Mathematics+Geometry+Math")]
    class Math: __il::Il2CppObject {
        methods {
            static fn Transform_RigidTransform0(transform: crate::Unity::Mathematics::RigidTransform, aabb: crate::Unity::Mathematics::Geometry::MinMaxAABB) -> crate::Unity::Mathematics::Geometry::MinMaxAABB = "Transform";
            static fn Transform_float3x3_2(transform: crate::Unity::Mathematics::float3x3, aabb: crate::Unity::Mathematics::Geometry::MinMaxAABB) -> crate::Unity::Mathematics::Geometry::MinMaxAABB = "Transform";
            static fn Transform_float4x4_1(transform: crate::Unity::Mathematics::float4x4, aabb: crate::Unity::Mathematics::Geometry::MinMaxAABB) -> crate::Unity::Mathematics::Geometry::MinMaxAABB = "Transform";
        }
    }
}

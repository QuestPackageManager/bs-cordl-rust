use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Mathematics+Geometry+MinMaxAABB")]
cordl_type! {
    #[il2cpp("Unity.Mathematics.Geometry", "MinMaxAABB", feature = "Unity+Mathematics+Geometry+MinMaxAABB")]
    struct MinMaxAABB {
        implements {
            crate::System::IEquatable_1<crate::Unity::Mathematics::Geometry::MinMaxAABB>,
        }
        fields {
            pub Min: crate::Unity::Mathematics::float3,
            pub Max: crate::Unity::Mathematics::float3,
        }
        methods {
            inst fn Contains_MinMaxAABB1(aabb: crate::Unity::Mathematics::Geometry::MinMaxAABB) -> bool = "Contains";
            inst fn Contains_float3_0(point: crate::Unity::Mathematics::float3) -> bool = "Contains";
            static fn CreateFromCenterAndExtents(center: crate::Unity::Mathematics::float3, extents: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::Geometry::MinMaxAABB;
            static fn CreateFromCenterAndHalfExtents(center: crate::Unity::Mathematics::float3, halfExtents: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::Geometry::MinMaxAABB;
            inst fn Encapsulate_MinMaxAABB0(aabb: crate::Unity::Mathematics::Geometry::MinMaxAABB) = "Encapsulate";
            inst fn Encapsulate_float3_1(point: crate::Unity::Mathematics::float3) = "Encapsulate";
            inst fn Equals(other: crate::Unity::Mathematics::Geometry::MinMaxAABB) -> bool;
            inst fn Expand(signedDistance: f32);
            inst fn Overlaps(aabb: crate::Unity::Mathematics::Geometry::MinMaxAABB) -> bool;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(min: crate::Unity::Mathematics::float3, max: crate::Unity::Mathematics::float3) = ".ctor";
            inst fn get_Center() -> crate::Unity::Mathematics::float3;
            inst fn get_Extents() -> crate::Unity::Mathematics::float3;
            inst fn get_HalfExtents() -> crate::Unity::Mathematics::float3;
            inst fn get_IsValid() -> bool;
            inst fn get_SurfaceArea() -> f32;
        }
    }
}

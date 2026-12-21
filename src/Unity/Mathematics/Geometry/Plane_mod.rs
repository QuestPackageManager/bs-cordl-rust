use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Mathematics+Geometry+Plane")]
cordl_type! {
    #[il2cpp("Unity.Mathematics.Geometry", "Plane", feature = "Unity+Mathematics+Geometry+Plane")]
    struct Plane {
        fields {
            pub NormalAndDistance: crate::Unity::Mathematics::float4,
        }
        methods {
            inst fn CheckPlaneIsNormalized();
            static fn CreateFromUnitNormalAndDistance(unitNormal: crate::Unity::Mathematics::float3, distance: f32) -> crate::Unity::Mathematics::Geometry::Plane;
            static fn CreateFromUnitNormalAndPointInPlane(unitNormal: crate::Unity::Mathematics::float3, pointInPlane: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::Geometry::Plane;
            static fn Normalize_Plane0(plane: crate::Unity::Mathematics::Geometry::Plane) -> crate::Unity::Mathematics::Geometry::Plane = "Normalize";
            static fn Normalize_float4_1(planeCoefficients: crate::Unity::Mathematics::float4) -> crate::Unity::Mathematics::float4 = "Normalize";
            inst fn Projection(point: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::float3;
            inst fn SignedDistanceToPoint(point: crate::Unity::Mathematics::float3) -> f32;
            inst fn _ctor_f32_f32_f32_f32_0(coefficientA: f32, coefficientB: f32, coefficientC: f32, coefficientD: f32) = ".ctor";
            inst fn _ctor_float3_f32_1(normal: crate::Unity::Mathematics::float3, distance: f32) = ".ctor";
            inst fn _ctor_float3_float3_2(normal: crate::Unity::Mathematics::float3, pointInPlane: crate::Unity::Mathematics::float3) = ".ctor";
            inst fn _ctor_float3_float3_float3_3(vector1InPlane: crate::Unity::Mathematics::float3, vector2InPlane: crate::Unity::Mathematics::float3, pointInPlane: crate::Unity::Mathematics::float3) = ".ctor";
            inst fn get_Distance() -> f32;
            inst fn get_Flipped() -> crate::Unity::Mathematics::Geometry::Plane;
            inst fn get_Normal() -> crate::Unity::Mathematics::float3;
            static fn op_Implicit(plane: crate::Unity::Mathematics::Geometry::Plane) -> crate::Unity::Mathematics::float4;
            inst fn set_Distance(value: f32);
            inst fn set_Normal(value: crate::Unity::Mathematics::float3);
        }
    }
}

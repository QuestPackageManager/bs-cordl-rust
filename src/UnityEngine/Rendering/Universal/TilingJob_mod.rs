use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+TilingJob")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "TilingJob", feature = "UnityEngine+Rendering+Universal+TilingJob")]
    struct TilingJob {
        implements {
            crate::Unity::Jobs::IJobFor,
        }
        fields {
            pub lights: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::VisibleLight>,
            pub reflectionProbes: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::VisibleReflectionProbe>,
            pub reflectionProbeRotation: bool,
            pub tileRanges: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::Universal::InclusiveRange>,
            pub itemsPerTile: i32,
            pub rangesPerItem: i32,
            pub worldToViews: crate::UnityEngine::Rendering::Universal::Fixed2_1<crate::Unity::Mathematics::float4x4>,
            pub tileScale: crate::Unity::Mathematics::float2,
            pub tileScaleInv: crate::Unity::Mathematics::float2,
            pub viewPlaneBottoms: crate::UnityEngine::Rendering::Universal::Fixed2_1<f32>,
            pub viewPlaneTops: crate::UnityEngine::Rendering::Universal::Fixed2_1<f32>,
            pub viewToViewportScaleBiases: crate::UnityEngine::Rendering::Universal::Fixed2_1<crate::Unity::Mathematics::float4>,
            pub tileCount: crate::Unity::Mathematics::int2,
            pub near: f32,
            pub isOrthographic: bool,
            pub m_TileYRange: crate::UnityEngine::Rendering::Universal::InclusiveRange,
            pub m_Offset: i32,
            pub m_ViewIndex: i32,
            pub m_CenterOffset: crate::Unity::Mathematics::float2,
        }
        methods {
            static fn EvaluateNearConic(near: f32, o: crate::Unity::Mathematics::float3, d: crate::Unity::Mathematics::float3, r: f32, u: crate::Unity::Mathematics::float3, v: crate::Unity::Mathematics::float3, theta: f32) -> crate::Unity::Mathematics::float3;
            inst fn Execute(jobIndex: i32);
            inst fn ExpandOrthographic(positionVS: crate::Unity::Mathematics::float3);
            inst fn ExpandRangeOrthographic(range: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::InclusiveRange>, xVS: f32);
            inst fn ExpandY(positionVS: crate::Unity::Mathematics::float3);
            static fn FindNearConicTangentTheta(o: crate::Unity::Mathematics::float2, d: crate::Unity::Mathematics::float2, r: f32, u: crate::Unity::Mathematics::float2, v: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::float2;
            static fn FindNearConicYTheta(near: f32, o: crate::Unity::Mathematics::float3, d: crate::Unity::Mathematics::float3, r: f32, u: crate::Unity::Mathematics::float3, v: crate::Unity::Mathematics::float3, y: f32) -> crate::Unity::Mathematics::float2;
            static fn GetCircleClipPoints(circleCenter: crate::Unity::Mathematics::float3, circleNormal: crate::Unity::Mathematics::float3, circleRadius: f32, near: f32, p0: __il::ByRefMut<crate::Unity::Mathematics::float3>, p1: __il::ByRefMut<crate::Unity::Mathematics::float3>) -> bool;
            static fn GetConeSideTangentPoints(vertex: crate::Unity::Mathematics::float3, axis: crate::Unity::Mathematics::float3, cosHalfAngle: f32, circleRadius: f32, coneHeight: f32, range: f32, circleU: crate::Unity::Mathematics::float3, circleV: crate::Unity::Mathematics::float3, l1: __il::ByRefMut<crate::Unity::Mathematics::float3>, l2: __il::ByRefMut<crate::Unity::Mathematics::float3>);
            static fn GetProjectedCircleHorizon(center: crate::Unity::Mathematics::float2, radius: f32, U: crate::Unity::Mathematics::float2, V: crate::Unity::Mathematics::float2, uv1: __il::ByRefMut<crate::Unity::Mathematics::float2>, uv2: __il::ByRefMut<crate::Unity::Mathematics::float2>);
            static fn GetSphereHorizon(center: crate::Unity::Mathematics::float2, radius: f32, near: f32, clipRadius: f32, p0: __il::ByRefMut<crate::Unity::Mathematics::float2>, p1: __il::ByRefMut<crate::Unity::Mathematics::float2>);
            static fn GetSphereYPlaneHorizon(center: crate::Unity::Mathematics::float3, sphereRadius: f32, near: f32, clipRadius: f32, y: f32, left: __il::ByRefMut<crate::Unity::Mathematics::float3>, right: __il::ByRefMut<crate::Unity::Mathematics::float3>);
            static fn IntersectCircleYPlane(y: f32, circleCenter: crate::Unity::Mathematics::float3, circleNormal: crate::Unity::Mathematics::float3, circleU: crate::Unity::Mathematics::float3, circleV: crate::Unity::Mathematics::float3, circleRadius: f32, p1: __il::ByRefMut<crate::Unity::Mathematics::float3>, p2: __il::ByRefMut<crate::Unity::Mathematics::float3>) -> bool;
            static fn IntersectEllipseLine(a: f32, b: f32, line: crate::Unity::Mathematics::float3) -> crate::System::ValueTuple_2<f32, f32>;
            inst fn TileLight(lightIndex: i32);
            inst fn TileLightOrthographic(lightIndex: i32);
            inst fn TileReflectionProbe(index: i32);
            inst fn ViewToTileSpace(positionVS: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::float2;
            inst fn ViewToTileSpaceOrthographic(positionVS: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::float2;
            static fn _TileLightOrthographic_g__SpherePointIsValid_21_0(p: crate::Unity::Mathematics::float3, arg1: __il::ByRefMut<__il::ValueTypePadding<156>>) -> bool = "<TileLightOrthographic>g__SpherePointIsValid|21_0";
            static fn _TileLight_g__ConicPointIsValid_20_1(p: crate::Unity::Mathematics::float3, arg1: __il::ByRefMut<__il::ValueTypePadding<160>>) -> bool = "<TileLight>g__ConicPointIsValid|20_1";
            static fn _TileLight_g__SpherePointIsValid_20_0(p: crate::Unity::Mathematics::float3, arg1: __il::ByRefMut<__il::ValueTypePadding<160>>) -> bool = "<TileLight>g__SpherePointIsValid|20_0";
            static fn square(x: f32) -> f32;
        }
    }
}

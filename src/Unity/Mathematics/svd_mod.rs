use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Mathematics+svd")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "svd", feature = "Unity+Mathematics+svd")]
    class svd: __il::Il2CppObject {
        consts {
            k_EpsilonDeterminant: f32 = 0.000001f32;
            k_EpsilonNormal: f32 = 0.000000000000000000000000000001f32;
            k_EpsilonNormalSqrt: f32 = 0.000000000000001f32;
            k_EpsilonRCP: f32 = 0.000000001f32;
        }
        methods {
            static fn approxGivensQuat(pq: crate::Unity::Mathematics::float3, mask: crate::Unity::Mathematics::float4) -> crate::Unity::Mathematics::quaternion;
            static fn condNegSwap(c: bool, x: __il::ByRefMut<crate::Unity::Mathematics::float3>, y: __il::ByRefMut<crate::Unity::Mathematics::float3>);
            static fn condNegSwapQuat(c: bool, q: crate::Unity::Mathematics::quaternion, mask: crate::Unity::Mathematics::float4) -> crate::Unity::Mathematics::quaternion;
            static fn condSwap(c: bool, x: __il::ByRefMut<f32>, y: __il::ByRefMut<f32>);
            static fn givensQRFactorization(b: crate::Unity::Mathematics::float3x3, r: __il::ByRefMut<crate::Unity::Mathematics::float3x3>) -> crate::Unity::Mathematics::quaternion;
            static fn jacobiIteration(s: __il::ByRefMut<crate::Unity::Mathematics::float3x3>, iterations: i32) -> crate::Unity::Mathematics::quaternion;
            static fn qrGivensQuat(pq: crate::Unity::Mathematics::float2, mask: crate::Unity::Mathematics::float4) -> crate::Unity::Mathematics::quaternion;
            static fn rcpsafe(x: crate::Unity::Mathematics::float3, epsilon: f32) -> crate::Unity::Mathematics::float3;
            static fn singularValuesDecomposition(a: crate::Unity::Mathematics::float3x3, u: __il::ByRefMut<crate::Unity::Mathematics::quaternion>, v: __il::ByRefMut<crate::Unity::Mathematics::quaternion>) -> crate::Unity::Mathematics::float3;
            static fn sortSingularValues(b: __il::ByRefMut<crate::Unity::Mathematics::float3x3>, v: __il::ByRefMut<crate::Unity::Mathematics::quaternion>);
            static fn svdInverse(a: crate::Unity::Mathematics::float3x3) -> crate::Unity::Mathematics::float3x3;
            static fn svdRotation(a: crate::Unity::Mathematics::float3x3) -> crate::Unity::Mathematics::quaternion;
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Mathematics+noise")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "noise", feature = "Unity+Mathematics+noise")]
    class noise: __il::Il2CppObject {
        methods {
            static fn cellular2x2(P: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::float2;
            static fn cellular2x2x2(P: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::float2;
            static fn cellular_float2_0(P: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::float2 = "cellular";
            static fn cellular_float3_1(P: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::float2 = "cellular";
            static fn cnoise_float2_0(P: crate::Unity::Mathematics::float2) -> f32 = "cnoise";
            static fn cnoise_float3_1(P: crate::Unity::Mathematics::float3) -> f32 = "cnoise";
            static fn cnoise_float4_2(P: crate::Unity::Mathematics::float4) -> f32 = "cnoise";
            static fn fade_float2_0(t: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::float2 = "fade";
            static fn fade_float3_1(t: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::float3 = "fade";
            static fn fade_float4_2(t: crate::Unity::Mathematics::float4) -> crate::Unity::Mathematics::float4 = "fade";
            static fn grad4(j: f32, ip: crate::Unity::Mathematics::float4) -> crate::Unity::Mathematics::float4;
            static fn mod289_f32_0(x: f32) -> f32 = "mod289";
            static fn mod289_float2_1(x: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::float2 = "mod289";
            static fn mod289_float3_2(x: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::float3 = "mod289";
            static fn mod289_float4_3(x: crate::Unity::Mathematics::float4) -> crate::Unity::Mathematics::float4 = "mod289";
            static fn mod7_float3_0(x: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::float3 = "mod7";
            static fn mod7_float4_1(x: crate::Unity::Mathematics::float4) -> crate::Unity::Mathematics::float4 = "mod7";
            static fn permute_f32_0(x: f32) -> f32 = "permute";
            static fn permute_float3_1(x: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::float3 = "permute";
            static fn permute_float4_2(x: crate::Unity::Mathematics::float4) -> crate::Unity::Mathematics::float4 = "permute";
            static fn pnoise_float2_float2_0(P: crate::Unity::Mathematics::float2, rep: crate::Unity::Mathematics::float2) -> f32 = "pnoise";
            static fn pnoise_float3_float3_1(P: crate::Unity::Mathematics::float3, rep: crate::Unity::Mathematics::float3) -> f32 = "pnoise";
            static fn pnoise_float4_float4_2(P: crate::Unity::Mathematics::float4, rep: crate::Unity::Mathematics::float4) -> f32 = "pnoise";
            static fn psrdnoise_f32_0(pos: crate::Unity::Mathematics::float2, per: crate::Unity::Mathematics::float2, rot: f32) -> crate::Unity::Mathematics::float3 = "psrdnoise";
            static fn psrdnoise_float2_float2_1(pos: crate::Unity::Mathematics::float2, per: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::float3 = "psrdnoise";
            static fn psrnoise_f32_0(pos: crate::Unity::Mathematics::float2, per: crate::Unity::Mathematics::float2, rot: f32) -> f32 = "psrnoise";
            static fn psrnoise_float2_float2_1(pos: crate::Unity::Mathematics::float2, per: crate::Unity::Mathematics::float2) -> f32 = "psrnoise";
            static fn rgrad2(p: crate::Unity::Mathematics::float2, rot: f32) -> crate::Unity::Mathematics::float2;
            static fn snoise_float2_0(v: crate::Unity::Mathematics::float2) -> f32 = "snoise";
            static fn snoise_float3_1(v: crate::Unity::Mathematics::float3) -> f32 = "snoise";
            static fn snoise_float3_ByRefMut2(v: crate::Unity::Mathematics::float3, gradient: __il::ByRefMut<crate::Unity::Mathematics::float3>) -> f32 = "snoise";
            static fn snoise_float4_3(v: crate::Unity::Mathematics::float4) -> f32 = "snoise";
            static fn srdnoise_f32_0(pos: crate::Unity::Mathematics::float2, rot: f32) -> crate::Unity::Mathematics::float3 = "srdnoise";
            static fn srdnoise_float2_1(pos: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::float3 = "srdnoise";
            static fn srnoise_f32_0(pos: crate::Unity::Mathematics::float2, rot: f32) -> f32 = "srnoise";
            static fn srnoise_float2_1(pos: crate::Unity::Mathematics::float2) -> f32 = "srnoise";
            static fn taylorInvSqrt_f32_0(r: f32) -> f32 = "taylorInvSqrt";
            static fn taylorInvSqrt_float4_1(r: crate::Unity::Mathematics::float4) -> crate::Unity::Mathematics::float4 = "taylorInvSqrt";
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Mathematics+Random")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "Random", feature = "Unity+Mathematics+Random")]
    struct Random {
        fields {
            pub state: u32,
        }
        methods {
            static fn CheckIndexForHash(index: u32);
            inst fn CheckInitState();
            inst fn CheckNextIntMax(max: i32);
            inst fn CheckNextIntMinMax(min: i32, max: i32);
            inst fn CheckNextUIntMinMax(min: u32, max: u32);
            inst fn CheckState();
            static fn CreateFromIndex(index: u32) -> crate::Unity::Mathematics::Random;
            inst fn InitState(seed: u32);
            inst fn NextBool() -> bool;
            inst fn NextBool2() -> crate::Unity::Mathematics::bool2;
            inst fn NextBool3() -> crate::Unity::Mathematics::bool3;
            inst fn NextBool4() -> crate::Unity::Mathematics::bool4;
            inst fn NextDouble2Direction() -> crate::Unity::Mathematics::double2;
            inst fn NextDouble2_0() -> crate::Unity::Mathematics::double2 = "NextDouble2";
            inst fn NextDouble2_double2_1(max: crate::Unity::Mathematics::double2) -> crate::Unity::Mathematics::double2 = "NextDouble2";
            inst fn NextDouble2_double2_double2_2(min: crate::Unity::Mathematics::double2, max: crate::Unity::Mathematics::double2) -> crate::Unity::Mathematics::double2 = "NextDouble2";
            inst fn NextDouble3Direction() -> crate::Unity::Mathematics::double3;
            inst fn NextDouble3_0() -> crate::Unity::Mathematics::double3 = "NextDouble3";
            inst fn NextDouble3_double3_1(max: crate::Unity::Mathematics::double3) -> crate::Unity::Mathematics::double3 = "NextDouble3";
            inst fn NextDouble3_double3_double3_2(min: crate::Unity::Mathematics::double3, max: crate::Unity::Mathematics::double3) -> crate::Unity::Mathematics::double3 = "NextDouble3";
            inst fn NextDouble4_0() -> crate::Unity::Mathematics::double4 = "NextDouble4";
            inst fn NextDouble4_double4_1(max: crate::Unity::Mathematics::double4) -> crate::Unity::Mathematics::double4 = "NextDouble4";
            inst fn NextDouble4_double4_double4_2(min: crate::Unity::Mathematics::double4, max: crate::Unity::Mathematics::double4) -> crate::Unity::Mathematics::double4 = "NextDouble4";
            inst fn NextDouble_0() -> f64 = "NextDouble";
            inst fn NextDouble_f64_1(max: f64) -> f64 = "NextDouble";
            inst fn NextDouble_f64_f64_2(min: f64, max: f64) -> f64 = "NextDouble";
            inst fn NextFloat2Direction() -> crate::Unity::Mathematics::float2;
            inst fn NextFloat2_0() -> crate::Unity::Mathematics::float2 = "NextFloat2";
            inst fn NextFloat2_float2_1(max: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::float2 = "NextFloat2";
            inst fn NextFloat2_float2_float2_2(min: crate::Unity::Mathematics::float2, max: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::float2 = "NextFloat2";
            inst fn NextFloat3Direction() -> crate::Unity::Mathematics::float3;
            inst fn NextFloat3_0() -> crate::Unity::Mathematics::float3 = "NextFloat3";
            inst fn NextFloat3_float3_1(max: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::float3 = "NextFloat3";
            inst fn NextFloat3_float3_float3_2(min: crate::Unity::Mathematics::float3, max: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::float3 = "NextFloat3";
            inst fn NextFloat4_0() -> crate::Unity::Mathematics::float4 = "NextFloat4";
            inst fn NextFloat4_float4_1(max: crate::Unity::Mathematics::float4) -> crate::Unity::Mathematics::float4 = "NextFloat4";
            inst fn NextFloat4_float4_float4_2(min: crate::Unity::Mathematics::float4, max: crate::Unity::Mathematics::float4) -> crate::Unity::Mathematics::float4 = "NextFloat4";
            inst fn NextFloat_0() -> f32 = "NextFloat";
            inst fn NextFloat_f32_1(max: f32) -> f32 = "NextFloat";
            inst fn NextFloat_f32_f32_2(min: f32, max: f32) -> f32 = "NextFloat";
            inst fn NextInt2_0() -> crate::Unity::Mathematics::int2 = "NextInt2";
            inst fn NextInt2_int2_1(max: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::int2 = "NextInt2";
            inst fn NextInt2_int2_int2_2(min: crate::Unity::Mathematics::int2, max: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::int2 = "NextInt2";
            inst fn NextInt3_0() -> crate::Unity::Mathematics::int3 = "NextInt3";
            inst fn NextInt3_int3_1(max: crate::Unity::Mathematics::int3) -> crate::Unity::Mathematics::int3 = "NextInt3";
            inst fn NextInt3_int3_int3_2(min: crate::Unity::Mathematics::int3, max: crate::Unity::Mathematics::int3) -> crate::Unity::Mathematics::int3 = "NextInt3";
            inst fn NextInt4_0() -> crate::Unity::Mathematics::int4 = "NextInt4";
            inst fn NextInt4_int4_1(max: crate::Unity::Mathematics::int4) -> crate::Unity::Mathematics::int4 = "NextInt4";
            inst fn NextInt4_int4_int4_2(min: crate::Unity::Mathematics::int4, max: crate::Unity::Mathematics::int4) -> crate::Unity::Mathematics::int4 = "NextInt4";
            inst fn NextInt_0() -> i32 = "NextInt";
            inst fn NextInt_i32_1(max: i32) -> i32 = "NextInt";
            inst fn NextInt_i32_i32_2(min: i32, max: i32) -> i32 = "NextInt";
            inst fn NextQuaternionRotation() -> crate::Unity::Mathematics::quaternion;
            inst fn NextState() -> u32;
            inst fn NextUInt2_0() -> crate::Unity::Mathematics::uint2 = "NextUInt2";
            inst fn NextUInt2_uint2_1(max: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::uint2 = "NextUInt2";
            inst fn NextUInt2_uint2_uint2_2(min: crate::Unity::Mathematics::uint2, max: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::uint2 = "NextUInt2";
            inst fn NextUInt3_0() -> crate::Unity::Mathematics::uint3 = "NextUInt3";
            inst fn NextUInt3_uint3_1(max: crate::Unity::Mathematics::uint3) -> crate::Unity::Mathematics::uint3 = "NextUInt3";
            inst fn NextUInt3_uint3_uint3_2(min: crate::Unity::Mathematics::uint3, max: crate::Unity::Mathematics::uint3) -> crate::Unity::Mathematics::uint3 = "NextUInt3";
            inst fn NextUInt4_0() -> crate::Unity::Mathematics::uint4 = "NextUInt4";
            inst fn NextUInt4_uint4_1(max: crate::Unity::Mathematics::uint4) -> crate::Unity::Mathematics::uint4 = "NextUInt4";
            inst fn NextUInt4_uint4_uint4_2(min: crate::Unity::Mathematics::uint4, max: crate::Unity::Mathematics::uint4) -> crate::Unity::Mathematics::uint4 = "NextUInt4";
            inst fn NextUInt_0() -> u32 = "NextUInt";
            inst fn NextUInt_u32_1(max: u32) -> u32 = "NextUInt";
            inst fn NextUInt_u32_u32_2(min: u32, max: u32) -> u32 = "NextUInt";
            static fn WangHash(n: u32) -> u32;
            inst fn _ctor(seed: u32) = ".ctor";
        }
    }
}

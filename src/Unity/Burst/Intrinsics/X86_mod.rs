use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Burst+Intrinsics+X86")]
cordl_type! {
    #[il2cpp("Unity.Burst.Intrinsics", "X86", feature = "Unity+Burst+Intrinsics+X86")]
    class X86: __il::Il2CppObject {
        types {
            #[cfg(feature = "Unity+Burst+Intrinsics+X86+Avx")]
            pub Avx = crate::Unity::Burst::Intrinsics::X86_Avx;
            #[cfg(feature = "Unity+Burst+Intrinsics+X86+Avx2")]
            pub Avx2 = crate::Unity::Burst::Intrinsics::X86_Avx2;
            #[cfg(feature = "Unity+Burst+Intrinsics+X86+Bmi1")]
            pub Bmi1 = crate::Unity::Burst::Intrinsics::X86_Bmi1;
            #[cfg(feature = "Unity+Burst+Intrinsics+X86+Bmi2")]
            pub Bmi2 = crate::Unity::Burst::Intrinsics::X86_Bmi2;
            #[cfg(feature = "Unity+Burst+Intrinsics+X86+DoGetCSRTrampoline_0000012A_BurstDirectCall")]
            pub DoGetCSRTrampoline_0000012A_BurstDirectCall = crate::Unity::Burst::Intrinsics::X86_DoGetCSRTrampoline_0000012A_BurstDirectCall;
            #[cfg(feature = "Unity+Burst+Intrinsics+X86+DoGetCSRTrampoline_0000012A_PostfixBurstDelegate")]
            pub DoGetCSRTrampoline_0000012A_PostfixBurstDelegate = crate::Unity::Burst::Intrinsics::X86_DoGetCSRTrampoline_0000012A_PostfixBurstDelegate;
            #[cfg(feature = "Unity+Burst+Intrinsics+X86+DoSetCSRTrampoline_00000129_BurstDirectCall")]
            pub DoSetCSRTrampoline_00000129_BurstDirectCall = crate::Unity::Burst::Intrinsics::X86_DoSetCSRTrampoline_00000129_BurstDirectCall;
            #[cfg(feature = "Unity+Burst+Intrinsics+X86+DoSetCSRTrampoline_00000129_PostfixBurstDelegate")]
            pub DoSetCSRTrampoline_00000129_PostfixBurstDelegate = crate::Unity::Burst::Intrinsics::X86_DoSetCSRTrampoline_00000129_PostfixBurstDelegate;
            #[cfg(feature = "Unity+Burst+Intrinsics+X86+F16C")]
            pub F16C = crate::Unity::Burst::Intrinsics::X86_F16C;
            #[cfg(feature = "Unity+Burst+Intrinsics+X86+Fma")]
            pub Fma = crate::Unity::Burst::Intrinsics::X86_Fma;
            #[cfg(feature = "Unity+Burst+Intrinsics+X86+MXCSRBits")]
            pub MXCSRBits = crate::Unity::Burst::Intrinsics::X86_MXCSRBits;
            #[cfg(feature = "Unity+Burst+Intrinsics+X86+Popcnt")]
            pub Popcnt = crate::Unity::Burst::Intrinsics::X86_Popcnt;
            #[cfg(feature = "Unity+Burst+Intrinsics+X86+RoundingMode")]
            pub RoundingMode = crate::Unity::Burst::Intrinsics::X86_RoundingMode;
            #[cfg(feature = "Unity+Burst+Intrinsics+X86+RoundingScope")]
            pub RoundingScope = crate::Unity::Burst::Intrinsics::X86_RoundingScope;
            #[cfg(feature = "Unity+Burst+Intrinsics+X86+Sse")]
            pub Sse = crate::Unity::Burst::Intrinsics::X86_Sse;
            #[cfg(feature = "Unity+Burst+Intrinsics+X86+Sse2")]
            pub Sse2 = crate::Unity::Burst::Intrinsics::X86_Sse2;
            #[cfg(feature = "Unity+Burst+Intrinsics+X86+Sse3")]
            pub Sse3 = crate::Unity::Burst::Intrinsics::X86_Sse3;
            #[cfg(feature = "Unity+Burst+Intrinsics+X86+Sse4_1")]
            pub Sse4_1 = crate::Unity::Burst::Intrinsics::X86_Sse4_1;
            #[cfg(feature = "Unity+Burst+Intrinsics+X86+Sse4_2")]
            pub Sse4_2 = crate::Unity::Burst::Intrinsics::X86_Sse4_2;
            #[cfg(feature = "Unity+Burst+Intrinsics+X86+Ssse3")]
            pub Ssse3 = crate::Unity::Burst::Intrinsics::X86_Ssse3;
        }
        methods {
            static fn BurstIntrinsicGetCSRFromManaged() -> i32;
            static fn BurstIntrinsicSetCSRFromManaged(_cordl__: i32);
            static fn DoGetCSRTrampoline() -> i32;
            static fn DoGetCSRTrampoline_BurstManaged() -> i32 = "DoGetCSRTrampoline$BurstManaged";
            static fn DoSetCSRTrampoline(bits: i32);
            static fn DoSetCSRTrampoline_BurstManaged(bits: i32) = "DoSetCSRTrampoline$BurstManaged";
            static fn GenericCSharpLoad(ptr: __il::Gc<__il::Il2CppObject>) -> crate::Unity::Burst::Intrinsics::v128;
            static fn GenericCSharpStore(ptr: __il::Gc<__il::Il2CppObject>, val: crate::Unity::Burst::Intrinsics::v128);
            static fn IsNaN_u32_0(v: u32) -> bool = "IsNaN";
            static fn IsNaN_u64_1(v: u64) -> bool = "IsNaN";
            static fn Saturate_To_Int16(val: i32) -> i16;
            static fn Saturate_To_Int8(val: i32) -> i8;
            static fn Saturate_To_UnsignedInt16(val: i32) -> u16;
            static fn Saturate_To_UnsignedInt8(val: i32) -> u8;
            static fn get_MXCSR() -> crate::Unity::Burst::Intrinsics::X86_MXCSRBits;
            static fn getcsr_raw() -> i32;
            static fn set_MXCSR(value: crate::Unity::Burst::Intrinsics::X86_MXCSRBits);
            static fn setcsr_raw(bits: i32);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+Intrinsics+X86+Avx")]
cordl_type! {
    #[il2cpp("Unity.Burst.Intrinsics", "X86/Avx", feature = "Unity+Burst+Intrinsics+X86+Avx")]
    class X86_Avx: __il::Il2CppObject {
        types {
            #[cfg(feature = "Unity+Burst+Intrinsics+X86+Avx+CMP")]
            pub CMP = crate::Unity::Burst::Intrinsics::X86_Avx_CMP;
        }
        methods {
            static fn Select4(src1: crate::Unity::Burst::Intrinsics::v256, src2: crate::Unity::Burst::Intrinsics::v256, control: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn broadcast_ss(ptr: __il::Gc<__il::Il2CppObject>) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmp_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmp_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmp_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmp_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn get_IsAvxSupported() -> bool;
            static fn maskload_pd(mem_addr: __il::Gc<__il::Il2CppObject>, mask: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn maskload_ps(mem_addr: __il::Gc<__il::Il2CppObject>, mask: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn maskstore_pd(mem_addr: __il::Gc<__il::Il2CppObject>, mask: crate::Unity::Burst::Intrinsics::v128, a: crate::Unity::Burst::Intrinsics::v128);
            static fn maskstore_ps(mem_addr: __il::Gc<__il::Il2CppObject>, mask: crate::Unity::Burst::Intrinsics::v128, a: crate::Unity::Burst::Intrinsics::v128);
            static fn mm256_add_pd(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_add_ps(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_addsub_pd(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_addsub_ps(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_and_pd(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_and_ps(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_andnot_pd(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_andnot_ps(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_blend_pd(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_blend_ps(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_blendv_pd(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256, mask: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_blendv_ps(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256, mask: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_broadcast_pd(ptr: __il::Gc<__il::Il2CppObject>) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_broadcast_ps(ptr: __il::Gc<__il::Il2CppObject>) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_broadcast_sd(ptr: __il::Gc<__il::Il2CppObject>) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_broadcast_ss(ptr: __il::Gc<__il::Il2CppObject>) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_castpd128_pd256(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_castpd256_pd128(a: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v128;
            static fn mm256_castpd_ps(a: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_castpd_si256(a: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_castps128_ps256(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_castps256_ps128(a: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v128;
            static fn mm256_castps_pd(a: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_castps_si256(a: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_castsi128_si256(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_castsi256_pd(a: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_castsi256_ps(a: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_castsi256_si128(a: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v128;
            static fn mm256_ceil_pd(val: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_ceil_ps(val: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_cmp_pd(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_cmp_ps(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_cvtepi32_pd(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_cvtepi32_ps(a: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_cvtpd_epi32(a: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v128;
            static fn mm256_cvtpd_ps(a: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v128;
            static fn mm256_cvtps_epi32(a: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_cvtps_pd(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_cvtss_f32(a: crate::Unity::Burst::Intrinsics::v256) -> f32;
            static fn mm256_cvttpd_epi32(a: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v128;
            static fn mm256_cvttps_epi32(a: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_div_pd(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_div_ps(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_dp_ps(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_extract_epi32(a: crate::Unity::Burst::Intrinsics::v256, index: i32) -> i32;
            static fn mm256_extract_epi64(a: crate::Unity::Burst::Intrinsics::v256, index: i32) -> i64;
            static fn mm256_extractf128_pd(a: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn mm256_extractf128_ps(a: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn mm256_extractf128_si256(a: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn mm256_floor_pd(val: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_floor_ps(val: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_hadd_pd(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_hadd_ps(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_hsub_pd(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_hsub_ps(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_insert_epi16(a: crate::Unity::Burst::Intrinsics::v256, i: i32, index: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_insert_epi32(a: crate::Unity::Burst::Intrinsics::v256, i: i32, index: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_insert_epi64(a: crate::Unity::Burst::Intrinsics::v256, i: i64, index: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_insert_epi8(a: crate::Unity::Burst::Intrinsics::v256, i: i32, index: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_insertf128_pd(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_insertf128_ps(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_insertf128_si256(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_lddqu_si256(mem_addr: __il::Gc<__il::Il2CppObject>) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_load_pd(ptr: __il::Gc<__il::Il2CppObject>) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_load_ps(ptr: __il::Gc<__il::Il2CppObject>) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_load_si256(ptr: __il::Gc<__il::Il2CppObject>) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_loadu2_m128(hiaddr: __il::Gc<__il::Il2CppObject>, loaddr: __il::Gc<__il::Il2CppObject>) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_loadu2_m128d(hiaddr: __il::Gc<__il::Il2CppObject>, loaddr: __il::Gc<__il::Il2CppObject>) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_loadu2_m128i(hiaddr: __il::Gc<__il::Il2CppObject>, loaddr: __il::Gc<__il::Il2CppObject>) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_loadu_pd(ptr: __il::Gc<__il::Il2CppObject>) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_loadu_ps(ptr: __il::Gc<__il::Il2CppObject>) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_loadu_si256(ptr: __il::Gc<__il::Il2CppObject>) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_maskload_pd(mem_addr: __il::Gc<__il::Il2CppObject>, mask: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_maskload_ps(mem_addr: __il::Gc<__il::Il2CppObject>, mask: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_maskstore_pd(mem_addr: __il::Gc<__il::Il2CppObject>, mask: crate::Unity::Burst::Intrinsics::v256, a: crate::Unity::Burst::Intrinsics::v256);
            static fn mm256_maskstore_ps(mem_addr: __il::Gc<__il::Il2CppObject>, mask: crate::Unity::Burst::Intrinsics::v256, a: crate::Unity::Burst::Intrinsics::v256);
            static fn mm256_max_pd(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_max_ps(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_min_pd(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_min_ps(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_movedup_pd(a: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_movehdup_ps(a: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_moveldup_ps(a: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_movemask_pd(a: crate::Unity::Burst::Intrinsics::v256) -> i32;
            static fn mm256_movemask_ps(a: crate::Unity::Burst::Intrinsics::v256) -> i32;
            static fn mm256_mul_pd(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_mul_ps(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_or_pd(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_or_ps(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_permute2f128_pd(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_permute2f128_ps(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_permute2f128_si256(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_permute_pd(a: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_permute_ps(a: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_permutevar_pd(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_permutevar_ps(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_rcp_ps(a: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_round_pd(a: crate::Unity::Burst::Intrinsics::v256, rounding: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_round_ps(a: crate::Unity::Burst::Intrinsics::v256, rounding: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_rsqrt_ps(a: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_set1_epi16(a: i16) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_set1_epi32(a: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_set1_epi64x(a: i64) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_set1_epi8(a: u8) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_set1_pd(a: f64) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_set1_ps(a: f32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_set_epi16(e15_: i16, e14_: i16, e13_: i16, e12_: i16, e11_: i16, e10_: i16, e9_: i16, e8_: i16, e7_: i16, e6_: i16, e5_: i16, e4_: i16, e3_: i16, e2_: i16, e1_: i16, e0_: i16) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_set_epi32(e7: i32, e6: i32, e5: i32, e4: i32, e3: i32, e2: i32, e1: i32, e0: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_set_epi64x(e3: i64, e2: i64, e1: i64, e0: i64) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_set_epi8(e31_: u8, e30_: u8, e29_: u8, e28_: u8, e27_: u8, e26_: u8, e25_: u8, e24_: u8, e23_: u8, e22_: u8, e21_: u8, e20_: u8, e19_: u8, e18_: u8, e17_: u8, e16_: u8, e15_: u8, e14_: u8, e13_: u8, e12_: u8, e11_: u8, e10_: u8, e9_: u8, e8_: u8, e7_: u8, e6_: u8, e5_: u8, e4_: u8, e3_: u8, e2_: u8, e1_: u8, e0_: u8) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_set_m128(hi: crate::Unity::Burst::Intrinsics::v128, lo: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_set_m128d(hi: crate::Unity::Burst::Intrinsics::v128, lo: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_set_m128i(hi: crate::Unity::Burst::Intrinsics::v128, lo: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_set_pd(d: f64, c: f64, b: f64, a: f64) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_set_ps(e7: f32, e6: f32, e5: f32, e4: f32, e3: f32, e2: f32, e1: f32, e0: f32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_setr_epi16(e15_: i16, e14_: i16, e13_: i16, e12_: i16, e11_: i16, e10_: i16, e9_: i16, e8_: i16, e7_: i16, e6_: i16, e5_: i16, e4_: i16, e3_: i16, e2_: i16, e1_: i16, e0_: i16) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_setr_epi32(e7: i32, e6: i32, e5: i32, e4: i32, e3: i32, e2: i32, e1: i32, e0: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_setr_epi64x(e3: i64, e2: i64, e1: i64, e0: i64) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_setr_epi8(e31_: u8, e30_: u8, e29_: u8, e28_: u8, e27_: u8, e26_: u8, e25_: u8, e24_: u8, e23_: u8, e22_: u8, e21_: u8, e20_: u8, e19_: u8, e18_: u8, e17_: u8, e16_: u8, e15_: u8, e14_: u8, e13_: u8, e12_: u8, e11_: u8, e10_: u8, e9_: u8, e8_: u8, e7_: u8, e6_: u8, e5_: u8, e4_: u8, e3_: u8, e2_: u8, e1_: u8, e0_: u8) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_setr_m128(hi: crate::Unity::Burst::Intrinsics::v128, lo: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_setr_m128d(hi: crate::Unity::Burst::Intrinsics::v128, lo: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_setr_m128i(hi: crate::Unity::Burst::Intrinsics::v128, lo: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_setr_pd(d: f64, c: f64, b: f64, a: f64) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_setr_ps(e7: f32, e6: f32, e5: f32, e4: f32, e3: f32, e2: f32, e1: f32, e0: f32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_setzero_pd() -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_setzero_ps() -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_setzero_si256() -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_shuffle_pd(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_shuffle_ps(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_sqrt_pd(a: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_sqrt_ps(a: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_store_pd(ptr: __il::Gc<__il::Il2CppObject>, a: crate::Unity::Burst::Intrinsics::v256);
            static fn mm256_store_ps(ptr: __il::Gc<__il::Il2CppObject>, val: crate::Unity::Burst::Intrinsics::v256);
            static fn mm256_store_si256(ptr: __il::Gc<__il::Il2CppObject>, v: crate::Unity::Burst::Intrinsics::v256);
            static fn mm256_storeu2_m128(hiaddr: __il::Gc<__il::Il2CppObject>, loaddr: __il::Gc<__il::Il2CppObject>, val: crate::Unity::Burst::Intrinsics::v256);
            static fn mm256_storeu2_m128d(hiaddr: __il::Gc<__il::Il2CppObject>, loaddr: __il::Gc<__il::Il2CppObject>, val: crate::Unity::Burst::Intrinsics::v256);
            static fn mm256_storeu2_m128i(hiaddr: __il::Gc<__il::Il2CppObject>, loaddr: __il::Gc<__il::Il2CppObject>, val: crate::Unity::Burst::Intrinsics::v256);
            static fn mm256_storeu_pd(ptr: __il::Gc<__il::Il2CppObject>, a: crate::Unity::Burst::Intrinsics::v256);
            static fn mm256_storeu_ps(ptr: __il::Gc<__il::Il2CppObject>, a: crate::Unity::Burst::Intrinsics::v256);
            static fn mm256_storeu_si256(ptr: __il::Gc<__il::Il2CppObject>, v: crate::Unity::Burst::Intrinsics::v256);
            static fn mm256_stream_pd(mem_addr: __il::Gc<__il::Il2CppObject>, a: crate::Unity::Burst::Intrinsics::v256);
            static fn mm256_stream_ps(mem_addr: __il::Gc<__il::Il2CppObject>, a: crate::Unity::Burst::Intrinsics::v256);
            static fn mm256_stream_si256(mem_addr: __il::Gc<__il::Il2CppObject>, a: crate::Unity::Burst::Intrinsics::v256);
            static fn mm256_sub_pd(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_sub_ps(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_testc_pd(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> i32;
            static fn mm256_testc_ps(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> i32;
            static fn mm256_testc_si256(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> i32;
            static fn mm256_testnzc_pd(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> i32;
            static fn mm256_testnzc_ps(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> i32;
            static fn mm256_testnzc_si256(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> i32;
            static fn mm256_testz_pd(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> i32;
            static fn mm256_testz_ps(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> i32;
            static fn mm256_testz_si256(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> i32;
            static fn mm256_undefined_pd() -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_undefined_ps() -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_undefined_si256() -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_unpackhi_pd(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_unpackhi_ps(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_unpacklo_pd(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_unpacklo_ps(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_xor_pd(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_xor_ps(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_zeroall();
            static fn mm256_zeroupper();
            static fn mm256_zextpd128_pd256(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_zextps128_ps256(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_zextsi128_si256(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn permute_pd(a: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn permute_ps(a: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn permutevar_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn permutevar_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn testc_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn testc_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn testnzc_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn testnzc_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn testz_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn testz_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn undefined_pd() -> crate::Unity::Burst::Intrinsics::v128;
            static fn undefined_ps() -> crate::Unity::Burst::Intrinsics::v128;
            static fn undefined_si128() -> crate::Unity::Burst::Intrinsics::v128;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+Intrinsics+X86+Avx2")]
cordl_type! {
    #[il2cpp("Unity.Burst.Intrinsics", "X86/Avx2", feature = "Unity+Burst+Intrinsics+X86+Avx2")]
    class X86_Avx2: __il::Il2CppObject {
        methods {
            static fn EmulatedGather_Il2CppObject_Il2CppObject_Il2CppObject_i32_i32_Il2CppObject0<T, U>(dptr: __il::Gc<__il::Il2CppObject>, base_addr: __il::Gc<__il::Il2CppObject>, indexPtr: __il::Gc<__il::Il2CppObject>, scale: i32, n: i32, mask: __il::Gc<__il::Il2CppObject>) = "EmulatedGather";
            static fn EmulatedGather_Il2CppObject_Il2CppObject_Il2CppObject_i32_i32_Il2CppObject1<T, U>(dptr: __il::Gc<__il::Il2CppObject>, base_addr: __il::Gc<__il::Il2CppObject>, indexPtr: __il::Gc<__il::Il2CppObject>, scale: i32, n: i32, mask: __il::Gc<__il::Il2CppObject>) = "EmulatedGather";
            static fn blend_epi32(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn broadcastb_epi8(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn broadcastd_epi32(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn broadcastq_epi64(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn broadcastsd_pd(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn broadcastss_ps(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn broadcastw_epi16(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn get_IsAvx2Supported() -> bool;
            static fn i32gather_epi32(base_addr: __il::Gc<__il::Il2CppObject>, vindex: crate::Unity::Burst::Intrinsics::v128, scale: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn i32gather_epi64(base_addr: __il::Gc<__il::Il2CppObject>, vindex: crate::Unity::Burst::Intrinsics::v128, scale: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn i32gather_pd(base_addr: __il::Gc<__il::Il2CppObject>, vindex: crate::Unity::Burst::Intrinsics::v128, scale: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn i32gather_ps(base_addr: __il::Gc<__il::Il2CppObject>, vindex: crate::Unity::Burst::Intrinsics::v128, scale: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn i64gather_epi32(base_addr: __il::Gc<__il::Il2CppObject>, vindex: crate::Unity::Burst::Intrinsics::v128, scale: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn i64gather_epi64(base_addr: __il::Gc<__il::Il2CppObject>, vindex: crate::Unity::Burst::Intrinsics::v128, scale: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn i64gather_pd(base_addr: __il::Gc<__il::Il2CppObject>, vindex: crate::Unity::Burst::Intrinsics::v128, scale: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn i64gather_ps(base_addr: __il::Gc<__il::Il2CppObject>, vindex: crate::Unity::Burst::Intrinsics::v128, scale: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn mask_i32gather_epi32(src: crate::Unity::Burst::Intrinsics::v128, base_addr: __il::Gc<__il::Il2CppObject>, vindex: crate::Unity::Burst::Intrinsics::v128, mask: crate::Unity::Burst::Intrinsics::v128, scale: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn mask_i32gather_epi64(src: crate::Unity::Burst::Intrinsics::v128, base_addr: __il::Gc<__il::Il2CppObject>, vindex: crate::Unity::Burst::Intrinsics::v128, mask: crate::Unity::Burst::Intrinsics::v128, scale: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn mask_i32gather_pd(src: crate::Unity::Burst::Intrinsics::v128, base_addr: __il::Gc<__il::Il2CppObject>, vindex: crate::Unity::Burst::Intrinsics::v128, mask: crate::Unity::Burst::Intrinsics::v128, scale: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn mask_i32gather_ps(src: crate::Unity::Burst::Intrinsics::v128, base_addr: __il::Gc<__il::Il2CppObject>, vindex: crate::Unity::Burst::Intrinsics::v128, mask: crate::Unity::Burst::Intrinsics::v128, scale: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn mask_i64gather_epi32(src: crate::Unity::Burst::Intrinsics::v128, base_addr: __il::Gc<__il::Il2CppObject>, vindex: crate::Unity::Burst::Intrinsics::v128, mask: crate::Unity::Burst::Intrinsics::v128, scale: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn mask_i64gather_epi64(src: crate::Unity::Burst::Intrinsics::v128, base_addr: __il::Gc<__il::Il2CppObject>, vindex: crate::Unity::Burst::Intrinsics::v128, mask: crate::Unity::Burst::Intrinsics::v128, scale: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn mask_i64gather_pd(src: crate::Unity::Burst::Intrinsics::v128, base_addr: __il::Gc<__il::Il2CppObject>, vindex: crate::Unity::Burst::Intrinsics::v128, mask: crate::Unity::Burst::Intrinsics::v128, scale: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn mask_i64gather_ps(src: crate::Unity::Burst::Intrinsics::v128, base_addr: __il::Gc<__il::Il2CppObject>, vindex: crate::Unity::Burst::Intrinsics::v128, mask: crate::Unity::Burst::Intrinsics::v128, scale: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn maskload_epi32(mem_addr: __il::Gc<__il::Il2CppObject>, mask: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn maskload_epi64(mem_addr: __il::Gc<__il::Il2CppObject>, mask: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn maskstore_epi32(mem_addr: __il::Gc<__il::Il2CppObject>, mask: crate::Unity::Burst::Intrinsics::v128, a: crate::Unity::Burst::Intrinsics::v128);
            static fn maskstore_epi64(mem_addr: __il::Gc<__il::Il2CppObject>, mask: crate::Unity::Burst::Intrinsics::v128, a: crate::Unity::Burst::Intrinsics::v128);
            static fn mm256_abs_epi16(a: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_abs_epi32(a: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_abs_epi8(a: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_add_epi16(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_add_epi32(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_add_epi64(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_add_epi8(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_adds_epi16(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_adds_epi8(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_adds_epu16(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_adds_epu8(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_alignr_epi8(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_and_si256(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_andnot_si256(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_avg_epu16(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_avg_epu8(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_blend_epi16(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_blend_epi32(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_blendv_epi8(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256, mask: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_broadcastb_epi8(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_broadcastd_epi32(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_broadcastq_epi64(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_broadcastsd_pd(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_broadcastsi128_si256(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_broadcastss_ps(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_broadcastw_epi16(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_bslli_epi128(a: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_bsrli_epi128(a: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_cmpeq_epi16(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_cmpeq_epi32(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_cmpeq_epi64(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_cmpeq_epi8(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_cmpgt_epi16(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_cmpgt_epi32(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_cmpgt_epi64(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_cmpgt_epi8(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_cvtepi16_epi32(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_cvtepi16_epi64(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_cvtepi32_epi64(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_cvtepi8_epi16(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_cvtepi8_epi32(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_cvtepi8_epi64(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_cvtepu16_epi32(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_cvtepu16_epi64(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_cvtepu32_epi64(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_cvtepu8_epi16(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_cvtepu8_epi32(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_cvtepu8_epi64(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_cvtsd_f64(a: crate::Unity::Burst::Intrinsics::v256) -> f64;
            static fn mm256_cvtsi256_si32(a: crate::Unity::Burst::Intrinsics::v256) -> i32;
            static fn mm256_cvtsi256_si64(a: crate::Unity::Burst::Intrinsics::v256) -> i64;
            static fn mm256_extract_epi16(a: crate::Unity::Burst::Intrinsics::v256, index: i32) -> i32;
            static fn mm256_extract_epi8(a: crate::Unity::Burst::Intrinsics::v256, index: i32) -> i32;
            static fn mm256_extracti128_si256(a: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn mm256_hadd_epi16(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_hadd_epi32(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_hadds_epi16(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_hsub_epi16(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_hsub_epi32(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_hsubs_epi16(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_i32gather_epi32(base_addr: __il::Gc<__il::Il2CppObject>, vindex: crate::Unity::Burst::Intrinsics::v256, scale: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_i32gather_epi64(base_addr: __il::Gc<__il::Il2CppObject>, vindex: crate::Unity::Burst::Intrinsics::v128, scale: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_i32gather_pd(base_addr: __il::Gc<__il::Il2CppObject>, vindex: crate::Unity::Burst::Intrinsics::v128, scale: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_i32gather_ps(base_addr: __il::Gc<__il::Il2CppObject>, vindex: crate::Unity::Burst::Intrinsics::v256, scale: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_i64gather_epi32(base_addr: __il::Gc<__il::Il2CppObject>, vindex: crate::Unity::Burst::Intrinsics::v256, scale: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn mm256_i64gather_epi64(base_addr: __il::Gc<__il::Il2CppObject>, vindex: crate::Unity::Burst::Intrinsics::v256, scale: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_i64gather_pd(base_addr: __il::Gc<__il::Il2CppObject>, vindex: crate::Unity::Burst::Intrinsics::v256, scale: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_i64gather_ps(base_addr: __il::Gc<__il::Il2CppObject>, vindex: crate::Unity::Burst::Intrinsics::v256, scale: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn mm256_inserti128_si256(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_madd_epi16(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_maddubs_epi16(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_mask_i32gather_epi32(src: crate::Unity::Burst::Intrinsics::v256, base_addr: __il::Gc<__il::Il2CppObject>, vindex: crate::Unity::Burst::Intrinsics::v256, mask: crate::Unity::Burst::Intrinsics::v256, scale: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_mask_i32gather_epi64(src: crate::Unity::Burst::Intrinsics::v256, base_addr: __il::Gc<__il::Il2CppObject>, vindex: crate::Unity::Burst::Intrinsics::v128, mask: crate::Unity::Burst::Intrinsics::v256, scale: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_mask_i32gather_pd(src: crate::Unity::Burst::Intrinsics::v256, base_addr: __il::Gc<__il::Il2CppObject>, vindex: crate::Unity::Burst::Intrinsics::v128, mask: crate::Unity::Burst::Intrinsics::v256, scale: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_mask_i32gather_ps(src: crate::Unity::Burst::Intrinsics::v256, base_addr: __il::Gc<__il::Il2CppObject>, vindex: crate::Unity::Burst::Intrinsics::v256, mask: crate::Unity::Burst::Intrinsics::v256, scale: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_mask_i64gather_epi32(src: crate::Unity::Burst::Intrinsics::v128, base_addr: __il::Gc<__il::Il2CppObject>, vindex: crate::Unity::Burst::Intrinsics::v256, mask: crate::Unity::Burst::Intrinsics::v128, scale: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn mm256_mask_i64gather_epi64(src: crate::Unity::Burst::Intrinsics::v256, base_addr: __il::Gc<__il::Il2CppObject>, vindex: crate::Unity::Burst::Intrinsics::v256, mask: crate::Unity::Burst::Intrinsics::v256, scale: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_mask_i64gather_pd(src: crate::Unity::Burst::Intrinsics::v256, base_addr: __il::Gc<__il::Il2CppObject>, vindex: crate::Unity::Burst::Intrinsics::v256, mask: crate::Unity::Burst::Intrinsics::v256, scale: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_mask_i64gather_ps(src: crate::Unity::Burst::Intrinsics::v128, base_addr: __il::Gc<__il::Il2CppObject>, vindex: crate::Unity::Burst::Intrinsics::v256, mask: crate::Unity::Burst::Intrinsics::v128, scale: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn mm256_maskload_epi32(mem_addr: __il::Gc<__il::Il2CppObject>, mask: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_maskload_epi64(mem_addr: __il::Gc<__il::Il2CppObject>, mask: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_maskstore_epi32(mem_addr: __il::Gc<__il::Il2CppObject>, mask: crate::Unity::Burst::Intrinsics::v256, a: crate::Unity::Burst::Intrinsics::v256);
            static fn mm256_maskstore_epi64(mem_addr: __il::Gc<__il::Il2CppObject>, mask: crate::Unity::Burst::Intrinsics::v256, a: crate::Unity::Burst::Intrinsics::v256);
            static fn mm256_max_epi16(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_max_epi32(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_max_epi8(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_max_epu16(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_max_epu32(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_max_epu8(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_min_epi16(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_min_epi32(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_min_epi8(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_min_epu16(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_min_epu32(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_min_epu8(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_movemask_epi8(a: crate::Unity::Burst::Intrinsics::v256) -> i32;
            static fn mm256_mpsadbw_epu8(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_mul_epi32(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_mul_epu32(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_mulhi_epi16(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_mulhi_epu16(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_mulhrs_epi16(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_mullo_epi16(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_mullo_epi32(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_or_si256(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_packs_epi16(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_packs_epi32(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_packus_epi16(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_packus_epi32(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_permute2x128_si256(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_permute4x64_epi64(a: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_permute4x64_pd(a: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_permutevar8x32_epi32(a: crate::Unity::Burst::Intrinsics::v256, idx: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_permutevar8x32_ps(a: crate::Unity::Burst::Intrinsics::v256, idx: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_sad_epu8(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_shuffle_epi32(a: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_shuffle_epi8(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_shufflehi_epi16(a: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_shufflelo_epi16(a: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_sign_epi16(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_sign_epi32(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_sign_epi8(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_sll_epi16(a: crate::Unity::Burst::Intrinsics::v256, count: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_sll_epi32(a: crate::Unity::Burst::Intrinsics::v256, count: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_sll_epi64(a: crate::Unity::Burst::Intrinsics::v256, count: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_slli_epi16(a: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_slli_epi32(a: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_slli_epi64(a: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_slli_si256(a: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_sllv_epi32(a: crate::Unity::Burst::Intrinsics::v256, count: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_sllv_epi64(a: crate::Unity::Burst::Intrinsics::v256, count: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_sra_epi16(a: crate::Unity::Burst::Intrinsics::v256, count: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_sra_epi32(a: crate::Unity::Burst::Intrinsics::v256, count: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_srai_epi16(a: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_srai_epi32(a: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_srav_epi32(a: crate::Unity::Burst::Intrinsics::v256, count: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_srl_epi16(a: crate::Unity::Burst::Intrinsics::v256, count: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_srl_epi32(a: crate::Unity::Burst::Intrinsics::v256, count: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_srl_epi64(a: crate::Unity::Burst::Intrinsics::v256, count: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_srli_epi16(a: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_srli_epi32(a: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_srli_epi64(a: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_srli_si256(a: crate::Unity::Burst::Intrinsics::v256, imm8: i32) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_srlv_epi32(a: crate::Unity::Burst::Intrinsics::v256, count: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_srlv_epi64(a: crate::Unity::Burst::Intrinsics::v256, count: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_stream_load_si256(mem_addr: __il::Gc<__il::Il2CppObject>) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_sub_epi16(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_sub_epi32(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_sub_epi64(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_sub_epi8(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_subs_epi16(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_subs_epi8(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_subs_epu16(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_subs_epu8(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_unpackhi_epi16(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_unpackhi_epi32(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_unpackhi_epi64(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_unpackhi_epi8(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_unpacklo_epi16(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_unpacklo_epi32(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_unpacklo_epi64(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_unpacklo_epi8(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_xor_si256(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn sllv_epi32(a: crate::Unity::Burst::Intrinsics::v128, count: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn sllv_epi64(a: crate::Unity::Burst::Intrinsics::v128, count: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn srav_epi32(a: crate::Unity::Burst::Intrinsics::v128, count: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn srlv_epi32(a: crate::Unity::Burst::Intrinsics::v128, count: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn srlv_epi64(a: crate::Unity::Burst::Intrinsics::v128, count: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+Intrinsics+X86+Avx+CMP")]
cordl_type! {
    #[il2cpp("Unity.Burst.Intrinsics", "X86/Avx/CMP")]
    enum X86_Avx_CMP: i32 {
        EQ_OQ = 0i32,
        LT_OS = 1i32,
        LE_OS = 2i32,
        UNORD_Q = 3i32,
        NEQ_UQ = 4i32,
        NLT_US = 5i32,
        NLE_US = 6i32,
        ORD_Q = 7i32,
        EQ_UQ = 8i32,
        NGE_US = 9i32,
        NGT_US = 10i32,
        FALSE_OQ = 11i32,
        NEQ_OQ = 12i32,
        GE_OS = 13i32,
        GT_OS = 14i32,
        TRUE_UQ = 15i32,
        EQ_OS = 16i32,
        LT_OQ = 17i32,
        LE_OQ = 18i32,
        UNORD_S = 19i32,
        NEQ_US = 20i32,
        NLT_UQ = 21i32,
        NLE_UQ = 22i32,
        ORD_S = 23i32,
        EQ_US = 24i32,
        NGE_UQ = 25i32,
        NGT_UQ = 26i32,
        FALSE_OS = 27i32,
        NEQ_OS = 28i32,
        GE_OQ = 29i32,
        GT_OQ = 30i32,
        TRUE_US = 31i32,
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+Intrinsics+X86+Bmi1")]
cordl_type! {
    #[il2cpp("Unity.Burst.Intrinsics", "X86/Bmi1", feature = "Unity+Burst+Intrinsics+X86+Bmi1")]
    class X86_Bmi1: __il::Il2CppObject {
        methods {
            static fn andn_u32(a: u32, b: u32) -> u32;
            static fn andn_u64(a: u64, b: u64) -> u64;
            static fn bextr2_u32(a: u32, control: u32) -> u32;
            static fn bextr2_u64(a: u64, control: u64) -> u64;
            static fn bextr_u32(a: u32, start: u32, len: u32) -> u32;
            static fn bextr_u64(a: u64, start: u32, len: u32) -> u64;
            static fn blsi_u32(a: u32) -> u32;
            static fn blsi_u64(a: u64) -> u64;
            static fn blsmsk_u32(a: u32) -> u32;
            static fn blsmsk_u64(a: u64) -> u64;
            static fn blsr_u32(a: u32) -> u32;
            static fn blsr_u64(a: u64) -> u64;
            static fn get_IsBmi1Supported() -> bool;
            static fn tzcnt_u32(a: u32) -> u32;
            static fn tzcnt_u64(a: u64) -> u64;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+Intrinsics+X86+Bmi2")]
cordl_type! {
    #[il2cpp("Unity.Burst.Intrinsics", "X86/Bmi2", feature = "Unity+Burst+Intrinsics+X86+Bmi2")]
    class X86_Bmi2: __il::Il2CppObject {
        methods {
            static fn bzhi_u32(a: u32, index: u32) -> u32;
            static fn bzhi_u64(a: u64, index: u64) -> u64;
            static fn get_IsBmi2Supported() -> bool;
            static fn mulx_u32(a: u32, b: u32, hi: __il::ByRefMut<u32>) -> u32;
            static fn mulx_u64(a: u64, b: u64, hi: __il::ByRefMut<u64>) -> u64;
            static fn pdep_u32(a: u32, mask: u32) -> u32;
            static fn pdep_u64(a: u64, mask: u64) -> u64;
            static fn pext_u32(a: u32, mask: u32) -> u32;
            static fn pext_u64(a: u64, mask: u64) -> u64;
        }
    }
}
#[cfg(
    feature = "cordl_class_Unity+Burst+Intrinsics+X86+DoGetCSRTrampoline_0000012A_BurstDirectCall"
)]
cordl_type! {
    #[il2cpp("Unity.Burst.Intrinsics", "X86/DoGetCSRTrampoline_0000012A$BurstDirectCall", feature = "Unity+Burst+Intrinsics+X86+DoGetCSRTrampoline_0000012A_BurstDirectCall")]
    class X86_DoGetCSRTrampoline_0000012A_BurstDirectCall: __il::Il2CppObject {
        methods {
            static fn GetFunctionPointer() -> crate::System::IntPtr;
            static fn GetFunctionPointerDiscard(arg0: __il::ByRefMut<crate::System::IntPtr>);
            static fn Invoke() -> i32;
        }
    }
}
#[cfg(
    feature = "cordl_class_Unity+Burst+Intrinsics+X86+DoGetCSRTrampoline_0000012A_PostfixBurstDelegate"
)]
cordl_type! {
    #[il2cpp("Unity.Burst.Intrinsics", "X86/DoGetCSRTrampoline_0000012A$PostfixBurstDelegate", feature = "Unity+Burst+Intrinsics+X86+DoGetCSRTrampoline_0000012A_PostfixBurstDelegate")]
    class X86_DoGetCSRTrampoline_0000012A_PostfixBurstDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(arg0: __il::Gc<crate::System::AsyncCallback>, arg1: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(arg0: __il::Gc<crate::System::IAsyncResult>) -> i32;
            virtual(13) fn Invoke() -> i32;
            ctor fn New(arg0: __il::Gc<__il::Il2CppObject>, arg1: crate::System::IntPtr);
            inst fn _ctor(arg0: __il::Gc<__il::Il2CppObject>, arg1: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Unity+Burst+Intrinsics+X86+DoSetCSRTrampoline_00000129_BurstDirectCall"
)]
cordl_type! {
    #[il2cpp("Unity.Burst.Intrinsics", "X86/DoSetCSRTrampoline_00000129$BurstDirectCall", feature = "Unity+Burst+Intrinsics+X86+DoSetCSRTrampoline_00000129_BurstDirectCall")]
    class X86_DoSetCSRTrampoline_00000129_BurstDirectCall: __il::Il2CppObject {
        methods {
            static fn GetFunctionPointer() -> crate::System::IntPtr;
            static fn GetFunctionPointerDiscard(arg0: __il::ByRefMut<crate::System::IntPtr>);
            static fn Invoke(bits: i32);
        }
    }
}
#[cfg(
    feature = "cordl_class_Unity+Burst+Intrinsics+X86+DoSetCSRTrampoline_00000129_PostfixBurstDelegate"
)]
cordl_type! {
    #[il2cpp("Unity.Burst.Intrinsics", "X86/DoSetCSRTrampoline_00000129$PostfixBurstDelegate", feature = "Unity+Burst+Intrinsics+X86+DoSetCSRTrampoline_00000129_PostfixBurstDelegate")]
    class X86_DoSetCSRTrampoline_00000129_PostfixBurstDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(bits: i32, arg1: __il::Gc<crate::System::AsyncCallback>, arg2: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(arg0: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(bits: i32);
            ctor fn New(arg0: __il::Gc<__il::Il2CppObject>, arg1: crate::System::IntPtr);
            inst fn _ctor(arg0: __il::Gc<__il::Il2CppObject>, arg1: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+Intrinsics+X86+F16C")]
cordl_type! {
    #[il2cpp("Unity.Burst.Intrinsics", "X86/F16C", feature = "Unity+Burst+Intrinsics+X86+F16C")]
    class X86_F16C: __il::Il2CppObject {
        methods {
            static fn FloatToHalf(f: u32, rounding: i32) -> u16;
            static fn HalfToFloat(h: u16) -> u32;
            static fn cvtph_ps(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cvtps_ph(a: crate::Unity::Burst::Intrinsics::v128, rounding: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn get_IsF16CSupported() -> bool;
            static fn mm256_cvtph_ps(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_cvtps_ph(a: crate::Unity::Burst::Intrinsics::v256, rounding: i32) -> crate::Unity::Burst::Intrinsics::v128;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+Intrinsics+X86+Fma")]
cordl_type! {
    #[il2cpp("Unity.Burst.Intrinsics", "X86/Fma", feature = "Unity+Burst+Intrinsics+X86+Fma")]
    class X86_Fma: __il::Il2CppObject {
        types {
            #[cfg(feature = "Unity+Burst+Intrinsics+X86+Fma+Union")]
            pub Union = crate::Unity::Burst::Intrinsics::X86_Fma_Union;
        }
        methods {
            static fn FmaHelper(a: f32, b: f32, c: f32) -> f32;
            static fn FnmaHelper(a: f32, b: f32, c: f32) -> f32;
            static fn fmadd_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, c: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn fmadd_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, c: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn fmadd_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, c: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn fmadd_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, c: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn fmaddsub_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, c: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn fmaddsub_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, c: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn fmsub_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, c: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn fmsub_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, c: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn fmsub_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, c: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn fmsub_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, c: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn fmsubadd_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, c: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn fmsubadd_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, c: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn fnmadd_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, c: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn fnmadd_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, c: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn fnmadd_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, c: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn fnmadd_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, c: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn fnmsub_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, c: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn fnmsub_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, c: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn fnmsub_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, c: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn fnmsub_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, c: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn get_IsFmaSupported() -> bool;
            static fn mm256_fmadd_pd(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256, c: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_fmadd_ps(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256, c: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_fmaddsub_pd(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256, c: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_fmaddsub_ps(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256, c: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_fmsub_pd(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256, c: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_fmsub_ps(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256, c: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_fmsubadd_pd(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256, c: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_fmsubadd_ps(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256, c: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_fnmadd_pd(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256, c: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_fnmadd_ps(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256, c: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_fnmsub_pd(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256, c: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
            static fn mm256_fnmsub_ps(a: crate::Unity::Burst::Intrinsics::v256, b: crate::Unity::Burst::Intrinsics::v256, c: crate::Unity::Burst::Intrinsics::v256) -> crate::Unity::Burst::Intrinsics::v256;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+Intrinsics+X86+Fma+Union")]
cordl_type! {
    #[il2cpp("Unity.Burst.Intrinsics", "X86/Fma/Union", feature = "Unity+Burst+Intrinsics+X86+Fma+Union")]
    struct X86_Fma_Union, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<4, u32>,
        }
        accessors {
            safe fn f, set_f: f32 = 0x0;
            safe fn u, set_u: u32 = 0x0;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+Intrinsics+X86+MXCSRBits")]
cordl_type! {
    #[il2cpp("Unity.Burst.Intrinsics", "X86/MXCSRBits")]
    enum X86_MXCSRBits: i32 {
        RoundToNearest = 0i32,
        InvalidOperationFlag = 1i32,
        DenormalFlag = 2i32,
        DivideByZeroFlag = 4i32,
        OverflowFlag = 8i32,
        UnderflowFlag = 16i32,
        PrecisionFlag = 32i32,
        FlagMask = 63i32,
        DenormalsAreZeroes = 64i32,
        InvalidOperationMask = 128i32,
        DenormalOperationMask = 256i32,
        DivideByZeroMask = 512i32,
        OverflowMask = 1024i32,
        UnderflowMask = 2048i32,
        PrecisionMask = 4096i32,
        ExceptionMask = 8064i32,
        RoundDown = 8192i32,
        RoundUp = 16384i32,
        RoundTowardZero = 24576i32,
        FlushToZero = 32768i32,
        ;
        RoundingControlMask = RoundTowardZero,
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+Intrinsics+X86+Popcnt")]
cordl_type! {
    #[il2cpp("Unity.Burst.Intrinsics", "X86/Popcnt", feature = "Unity+Burst+Intrinsics+X86+Popcnt")]
    class X86_Popcnt: __il::Il2CppObject {
        methods {
            static fn get_IsPopcntSupported() -> bool;
            static fn popcnt_u32(v: u32) -> i32;
            static fn popcnt_u64(v: u64) -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+Intrinsics+X86+RoundingMode")]
cordl_type! {
    #[il2cpp("Unity.Burst.Intrinsics", "X86/RoundingMode")]
    enum X86_RoundingMode: i32 {
        FROUND_NINT = 0i32,
        FROUND_FLOOR = 1i32,
        FROUND_CEIL = 2i32,
        FROUND_TO_ZERO = 3i32,
        FROUND_CUR_DIRECTION = 4i32,
        FROUND_NINT_NOEXC = 8i32,
        FROUND_FLOOR_NOEXC = 9i32,
        FROUND_CEIL_NOEXC = 10i32,
        FROUND_TRUNC_NOEXC = 11i32,
        FROUND_NEARBYINT = 12i32,
        ;
        FROUND_RAISE_EXC = FROUND_NINT,
        FROUND_TO_NEAREST_INT = FROUND_NINT,
        FROUND_TO_NEG_INF = FROUND_FLOOR,
        FROUND_TO_POS_INF = FROUND_CEIL,
        FROUND_TRUNC = FROUND_TO_ZERO,
        FROUND_RINT = FROUND_CUR_DIRECTION,
        FROUND_NO_EXC = FROUND_NINT_NOEXC,
        FROUND_RINT_NOEXC = FROUND_NEARBYINT,
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+Intrinsics+X86+RoundingScope")]
cordl_type! {
    #[il2cpp("Unity.Burst.Intrinsics", "X86/RoundingScope", feature = "Unity+Burst+Intrinsics+X86+RoundingScope")]
    struct X86_RoundingScope {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub OldBits: crate::Unity::Burst::Intrinsics::X86_MXCSRBits,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor(roundingMode: crate::Unity::Burst::Intrinsics::X86_MXCSRBits) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+Intrinsics+X86+Sse")]
cordl_type! {
    #[il2cpp("Unity.Burst.Intrinsics", "X86/Sse", feature = "Unity+Burst+Intrinsics+X86+Sse")]
    class X86_Sse: __il::Il2CppObject {
        methods {
            static fn SHUFFLE(d: i32, c: i32, b: i32, a: i32) -> i32;
            static fn TRANSPOSE4_PS(row0: __il::ByRefMut<crate::Unity::Burst::Intrinsics::v128>, row1: __il::ByRefMut<crate::Unity::Burst::Intrinsics::v128>, row2: __il::ByRefMut<crate::Unity::Burst::Intrinsics::v128>, row3: __il::ByRefMut<crate::Unity::Burst::Intrinsics::v128>);
            static fn add_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn add_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn and_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn andnot_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpeq_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpeq_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpge_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpge_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpgt_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpgt_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmple_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmple_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmplt_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmplt_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpneq_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpneq_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpnge_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpnge_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpngt_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpngt_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpnle_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpnle_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpnlt_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpnlt_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpord_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpord_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpunord_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpunord_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn comieq_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn comige_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn comigt_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn comile_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn comilt_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn comineq_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn cvt_ss2si(a: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn cvtsi32_ss(a: crate::Unity::Burst::Intrinsics::v128, b: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cvtsi64_ss(a: crate::Unity::Burst::Intrinsics::v128, b: i64) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cvtss_f32(a: crate::Unity::Burst::Intrinsics::v128) -> f32;
            static fn cvtss_si32(a: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn cvtss_si64(a: crate::Unity::Burst::Intrinsics::v128) -> i64;
            static fn cvtt_ss2si(a: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn cvttss_si32(a: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn cvttss_si64(a: crate::Unity::Burst::Intrinsics::v128) -> i64;
            static fn div_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn div_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn get_IsSseSupported() -> bool;
            static fn load_ps(ptr: __il::Gc<__il::Il2CppObject>) -> crate::Unity::Burst::Intrinsics::v128;
            static fn loadu_ps(ptr: __il::Gc<__il::Il2CppObject>) -> crate::Unity::Burst::Intrinsics::v128;
            static fn loadu_si16(mem_addr: __il::Gc<__il::Il2CppObject>) -> crate::Unity::Burst::Intrinsics::v128;
            static fn loadu_si64(mem_addr: __il::Gc<__il::Il2CppObject>) -> crate::Unity::Burst::Intrinsics::v128;
            static fn max_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn max_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn min_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn min_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn move_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn movehl_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn movelh_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn movemask_ps(a: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn mul_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn mul_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn or_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn rcp_ps(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn rcp_ss(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn rsqrt_ps(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn rsqrt_ss(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn set1_ps(a: f32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn set_ps(e3: f32, e2: f32, e1: f32, e0: f32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn set_ps1(a: f32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn set_ss(a: f32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn setr_ps(e3: f32, e2: f32, e1: f32, e0: f32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn setzero_ps() -> crate::Unity::Burst::Intrinsics::v128;
            static fn shuffle_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn sqrt_ps(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn sqrt_ss(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn store_ps(ptr: __il::Gc<__il::Il2CppObject>, val: crate::Unity::Burst::Intrinsics::v128);
            static fn storeu_ps(ptr: __il::Gc<__il::Il2CppObject>, val: crate::Unity::Burst::Intrinsics::v128);
            static fn storeu_si16(mem_addr: __il::Gc<__il::Il2CppObject>, a: crate::Unity::Burst::Intrinsics::v128);
            static fn storeu_si64(mem_addr: __il::Gc<__il::Il2CppObject>, a: crate::Unity::Burst::Intrinsics::v128);
            static fn stream_ps(mem_addr: __il::Gc<__il::Il2CppObject>, a: crate::Unity::Burst::Intrinsics::v128);
            static fn sub_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn sub_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn ucomieq_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn ucomige_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn ucomigt_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn ucomile_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn ucomilt_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn ucomineq_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn unpackhi_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn unpacklo_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn xor_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+Intrinsics+X86+Sse2")]
cordl_type! {
    #[il2cpp("Unity.Burst.Intrinsics", "X86/Sse2", feature = "Unity+Burst+Intrinsics+X86+Sse2")]
    class X86_Sse2: __il::Il2CppObject {
        methods {
            static fn SHUFFLE2(x: i32, y: i32) -> i32;
            static fn add_epi16(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn add_epi32(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn add_epi64(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn add_epi8(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn add_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn add_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn adds_epi16(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn adds_epi8(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn adds_epu16(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn adds_epu8(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn and_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn and_si128(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn andnot_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn andnot_si128(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn avg_epu16(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn avg_epu8(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn bslli_si128(a: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn bsrli_si128(a: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn clflush(ptr: __il::Gc<__il::Il2CppObject>);
            static fn cmpeq_epi16(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpeq_epi32(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpeq_epi8(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpeq_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpeq_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpge_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpge_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpgt_epi16(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpgt_epi32(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpgt_epi8(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpgt_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpgt_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmple_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmple_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmplt_epi16(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmplt_epi32(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmplt_epi8(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmplt_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmplt_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpneq_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpneq_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpnge_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpnge_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpngt_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpngt_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpnle_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpnle_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpnlt_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpnlt_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpord_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpord_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpunord_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpunord_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn comieq_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn comige_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn comigt_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn comile_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn comilt_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn comineq_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn cvtepi32_pd(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cvtepi32_ps(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cvtpd_epi32(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cvtpd_ps(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cvtps_epi32(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cvtps_pd(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cvtsd_f64(a: crate::Unity::Burst::Intrinsics::v128) -> f64;
            static fn cvtsd_si32(a: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn cvtsd_si64(a: crate::Unity::Burst::Intrinsics::v128) -> i64;
            static fn cvtsd_si64x(a: crate::Unity::Burst::Intrinsics::v128) -> i64;
            static fn cvtsd_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cvtsi128_si32(a: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn cvtsi128_si64(a: crate::Unity::Burst::Intrinsics::v128) -> i64;
            static fn cvtsi128_si64x(a: crate::Unity::Burst::Intrinsics::v128) -> i64;
            static fn cvtsi32_sd(a: crate::Unity::Burst::Intrinsics::v128, b: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cvtsi32_si128(a: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cvtsi64_sd(a: crate::Unity::Burst::Intrinsics::v128, b: i64) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cvtsi64_si128(a: i64) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cvtsi64x_sd(a: crate::Unity::Burst::Intrinsics::v128, b: i64) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cvtsi64x_si128(a: i64) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cvtss_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cvttpd_epi32(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cvttps_epi32(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cvttsd_si32(a: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn cvttsd_si64(a: crate::Unity::Burst::Intrinsics::v128) -> i64;
            static fn cvttsd_si64x(a: crate::Unity::Burst::Intrinsics::v128) -> i64;
            static fn div_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn div_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn extract_epi16(a: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> u16;
            static fn get_IsSse2Supported() -> bool;
            static fn insert_epi16(a: crate::Unity::Burst::Intrinsics::v128, i: i32, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn load_si128(ptr: __il::Gc<__il::Il2CppObject>) -> crate::Unity::Burst::Intrinsics::v128;
            static fn loadu_si128(ptr: __il::Gc<__il::Il2CppObject>) -> crate::Unity::Burst::Intrinsics::v128;
            static fn loadu_si32(mem_addr: __il::Gc<__il::Il2CppObject>) -> crate::Unity::Burst::Intrinsics::v128;
            static fn madd_epi16(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn max_epi16(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn max_epu8(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn max_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn max_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn min_epi16(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn min_epu8(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn min_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn min_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn move_epi64(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn move_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn movemask_epi8(a: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn movemask_pd(a: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn mul_epu32(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn mul_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn mul_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn mulhi_epi16(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn mulhi_epu16(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn mullo_epi16(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn or_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn or_si128(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn packs_epi16(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn packs_epi32(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn packus_epi16(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn sad_epu8(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn set1_epi16(a: i16) -> crate::Unity::Burst::Intrinsics::v128;
            static fn set1_epi32(a: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn set1_epi64x(a: i64) -> crate::Unity::Burst::Intrinsics::v128;
            static fn set1_epi8(a: i8) -> crate::Unity::Burst::Intrinsics::v128;
            static fn set1_pd(a: f64) -> crate::Unity::Burst::Intrinsics::v128;
            static fn set_epi16(e7: i16, e6: i16, e5: i16, e4: i16, e3: i16, e2: i16, e1: i16, e0: i16) -> crate::Unity::Burst::Intrinsics::v128;
            static fn set_epi32(e3: i32, e2: i32, e1: i32, e0: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn set_epi64x(e1: i64, e0: i64) -> crate::Unity::Burst::Intrinsics::v128;
            static fn set_epi8(e15_: i8, e14_: i8, e13_: i8, e12_: i8, e11_: i8, e10_: i8, e9_: i8, e8_: i8, e7_: i8, e6_: i8, e5_: i8, e4_: i8, e3_: i8, e2_: i8, e1_: i8, e0_: i8) -> crate::Unity::Burst::Intrinsics::v128;
            static fn set_pd(e1: f64, e0: f64) -> crate::Unity::Burst::Intrinsics::v128;
            static fn set_pd1(a: f64) -> crate::Unity::Burst::Intrinsics::v128;
            static fn set_sd(a: f64) -> crate::Unity::Burst::Intrinsics::v128;
            static fn setr_epi16(e7: i16, e6: i16, e5: i16, e4: i16, e3: i16, e2: i16, e1: i16, e0: i16) -> crate::Unity::Burst::Intrinsics::v128;
            static fn setr_epi32(e3: i32, e2: i32, e1: i32, e0: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn setr_epi8(e15_: i8, e14_: i8, e13_: i8, e12_: i8, e11_: i8, e10_: i8, e9_: i8, e8_: i8, e7_: i8, e6_: i8, e5_: i8, e4_: i8, e3_: i8, e2_: i8, e1_: i8, e0_: i8) -> crate::Unity::Burst::Intrinsics::v128;
            static fn setr_pd(e1: f64, e0: f64) -> crate::Unity::Burst::Intrinsics::v128;
            static fn setzero_si128() -> crate::Unity::Burst::Intrinsics::v128;
            static fn shuffle_epi32(a: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn shuffle_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn shufflehi_epi16(a: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn shufflelo_epi16(a: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn sll_epi16(a: crate::Unity::Burst::Intrinsics::v128, count: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn sll_epi32(a: crate::Unity::Burst::Intrinsics::v128, count: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn sll_epi64(a: crate::Unity::Burst::Intrinsics::v128, count: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn slli_epi16(a: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn slli_epi32(a: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn slli_epi64(a: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn slli_si128(a: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn sqrt_pd(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn sqrt_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn sra_epi16(a: crate::Unity::Burst::Intrinsics::v128, count: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn sra_epi32(a: crate::Unity::Burst::Intrinsics::v128, count: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn srai_epi16(a: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn srai_epi32(a: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn srl_epi16(a: crate::Unity::Burst::Intrinsics::v128, count: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn srl_epi32(a: crate::Unity::Burst::Intrinsics::v128, count: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn srl_epi64(a: crate::Unity::Burst::Intrinsics::v128, count: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn srli_epi16(a: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn srli_epi32(a: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn srli_epi64(a: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn srli_si128(a: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn store_si128(ptr: __il::Gc<__il::Il2CppObject>, val: crate::Unity::Burst::Intrinsics::v128);
            static fn storeu_si128(ptr: __il::Gc<__il::Il2CppObject>, val: crate::Unity::Burst::Intrinsics::v128);
            static fn storeu_si32(mem_addr: __il::Gc<__il::Il2CppObject>, a: crate::Unity::Burst::Intrinsics::v128);
            static fn stream_pd(mem_addr: __il::Gc<__il::Il2CppObject>, a: crate::Unity::Burst::Intrinsics::v128);
            static fn stream_si128(mem_addr: __il::Gc<__il::Il2CppObject>, a: crate::Unity::Burst::Intrinsics::v128);
            static fn stream_si32(mem_addr: __il::Gc<__il::Il2CppObject>, a: i32);
            static fn stream_si64(mem_addr: __il::Gc<__il::Il2CppObject>, a: i64);
            static fn sub_epi16(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn sub_epi32(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn sub_epi64(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn sub_epi8(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn sub_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn sub_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn subs_epi16(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn subs_epi8(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn subs_epu16(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn subs_epu8(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn ucomieq_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn ucomige_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn ucomigt_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn ucomile_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn ucomilt_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn ucomineq_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn unpackhi_epi16(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn unpackhi_epi32(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn unpackhi_epi64(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn unpackhi_epi8(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn unpackhi_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn unpacklo_epi16(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn unpacklo_epi32(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn unpacklo_epi64(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn unpacklo_epi8(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn unpacklo_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn xor_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn xor_si128(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+Intrinsics+X86+Sse3")]
cordl_type! {
    #[il2cpp("Unity.Burst.Intrinsics", "X86/Sse3", feature = "Unity+Burst+Intrinsics+X86+Sse3")]
    class X86_Sse3: __il::Il2CppObject {
        methods {
            static fn addsub_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn addsub_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn get_IsSse3Supported() -> bool;
            static fn hadd_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn hadd_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn hsub_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn hsub_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn movedup_pd(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn movehdup_ps(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn moveldup_ps(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+Intrinsics+X86+Sse4_1")]
cordl_type! {
    #[il2cpp("Unity.Burst.Intrinsics", "X86/Sse4_1", feature = "Unity+Burst+Intrinsics+X86+Sse4_1")]
    class X86_Sse4_1: __il::Il2CppObject {
        methods {
            static fn MK_INSERTPS_NDX(srcField: i32, dstField: i32, zeroMask: i32) -> i32;
            static fn RoundDImpl(d: f64, roundingMode: i32) -> f64;
            static fn blend_epi16(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn blend_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn blend_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn blendv_epi8(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, mask: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn blendv_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, mask: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn blendv_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, mask: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn ceil_pd(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn ceil_ps(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn ceil_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn ceil_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpeq_epi64(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cvtepi16_epi32(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cvtepi16_epi64(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cvtepi32_epi64(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cvtepi8_epi16(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cvtepi8_epi32(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cvtepi8_epi64(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cvtepu16_epi32(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cvtepu16_epi64(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cvtepu32_epi64(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cvtepu8_epi16(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cvtepu8_epi32(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cvtepu8_epi64(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn dp_pd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn dp_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn extract_epi32(a: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> i32;
            static fn extract_epi64(a: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> i64;
            static fn extract_epi8(a: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> u8;
            static fn extract_ps(a: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> i32;
            static fn extractf_ps(a: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> f32;
            static fn floor_pd(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn floor_ps(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn floor_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn floor_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn get_IsSse41Supported() -> bool;
            static fn insert_epi32(a: crate::Unity::Burst::Intrinsics::v128, i: i32, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn insert_epi64(a: crate::Unity::Burst::Intrinsics::v128, i: i64, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn insert_epi8(a: crate::Unity::Burst::Intrinsics::v128, i: u8, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn insert_ps(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn max_epi32(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn max_epi8(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn max_epu16(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn max_epu32(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn min_epi32(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn min_epi8(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn min_epu16(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn min_epu32(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn minpos_epu16(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn mpsadbw_epu8(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn mul_epi32(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn mullo_epi32(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn packus_epi32(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn round_pd(a: crate::Unity::Burst::Intrinsics::v128, rounding: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn round_ps(a: crate::Unity::Burst::Intrinsics::v128, rounding: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn round_sd(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, rounding: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn round_ss(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, rounding: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn stream_load_si128(mem_addr: __il::Gc<__il::Il2CppObject>) -> crate::Unity::Burst::Intrinsics::v128;
            static fn test_all_ones(a: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn test_all_zeros(a: crate::Unity::Burst::Intrinsics::v128, mask: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn test_mix_ones_zeroes(a: crate::Unity::Burst::Intrinsics::v128, mask: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn testc_si128(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn testnzc_si128(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> i32;
            static fn testz_si128(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+Intrinsics+X86+Sse4_2")]
cordl_type! {
    #[il2cpp("Unity.Burst.Intrinsics", "X86/Sse4_2", feature = "Unity+Burst+Intrinsics+X86+Sse4_2")]
    class X86_Sse4_2: __il::Il2CppObject {
        types {
            #[cfg(feature = "Unity+Burst+Intrinsics+X86+Sse4_2+SIDD")]
            pub SIDD = crate::Unity::Burst::Intrinsics::X86_Sse4_2_SIDD;
            #[cfg(feature = "Unity+Burst+Intrinsics+X86+Sse4_2+StrBoolArray")]
            pub StrBoolArray = crate::Unity::Burst::Intrinsics::X86_Sse4_2_StrBoolArray;
        }
        methods {
            static fn ComputeStrCmpIntRes2<T>(a: __il::Gc<__il::Il2CppObject>, alen: i32, b: __il::Gc<__il::Il2CppObject>, blen: i32, len: i32, imm8: i32, allOnes: i32) -> i32;
            static fn ComputeStriOutput(len: i32, imm8: i32, intRes2: i32) -> i32;
            static fn ComputeStringLength<T>(ptr: __il::Gc<__il::Il2CppObject>, max: i32) -> i32;
            static fn ComputeStrmOutput<T>(len: i32, imm8: i32, allOnesT: T, intRes2: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpestra(a: crate::Unity::Burst::Intrinsics::v128, la: i32, b: crate::Unity::Burst::Intrinsics::v128, lb: i32, imm8: i32) -> i32;
            static fn cmpestrc(a: crate::Unity::Burst::Intrinsics::v128, la: i32, b: crate::Unity::Burst::Intrinsics::v128, lb: i32, imm8: i32) -> i32;
            static fn cmpestri(a: crate::Unity::Burst::Intrinsics::v128, la: i32, b: crate::Unity::Burst::Intrinsics::v128, lb: i32, imm8: i32) -> i32;
            static fn cmpestri_emulation<T>(a: __il::Gc<__il::Il2CppObject>, alen: i32, b: __il::Gc<__il::Il2CppObject>, blen: i32, len: i32, imm8: i32, allOnes: i32, allOnesT: T) -> i32;
            static fn cmpestrm(a: crate::Unity::Burst::Intrinsics::v128, la: i32, b: crate::Unity::Burst::Intrinsics::v128, lb: i32, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpestrm_emulation<T>(a: __il::Gc<__il::Il2CppObject>, alen: i32, b: __il::Gc<__il::Il2CppObject>, blen: i32, len: i32, imm8: i32, allOnes: i32, allOnesT: T) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpestro(a: crate::Unity::Burst::Intrinsics::v128, la: i32, b: crate::Unity::Burst::Intrinsics::v128, lb: i32, imm8: i32) -> i32;
            static fn cmpestrs(a: crate::Unity::Burst::Intrinsics::v128, la: i32, b: crate::Unity::Burst::Intrinsics::v128, lb: i32, imm8: i32) -> i32;
            static fn cmpestrz(a: crate::Unity::Burst::Intrinsics::v128, la: i32, b: crate::Unity::Burst::Intrinsics::v128, lb: i32, imm8: i32) -> i32;
            static fn cmpgt_epi64(val1: crate::Unity::Burst::Intrinsics::v128, val2: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpistra(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> i32;
            static fn cmpistrc(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> i32;
            static fn cmpistri(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> i32;
            static fn cmpistri_emulation<T>(a: __il::Gc<__il::Il2CppObject>, b: __il::Gc<__il::Il2CppObject>, len: i32, imm8: i32, allOnes: i32, allOnesT: T) -> i32;
            static fn cmpistrm(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpistrm_emulation<T>(a: __il::Gc<__il::Il2CppObject>, b: __il::Gc<__il::Il2CppObject>, len: i32, imm8: i32, allOnes: i32, allOnesT: T) -> crate::Unity::Burst::Intrinsics::v128;
            static fn cmpistro(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> i32;
            static fn cmpistrs(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> i32;
            static fn cmpistrz(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, imm8: i32) -> i32;
            static fn crc32_u16(crc: u32, v: u16) -> u32;
            static fn crc32_u32(crc: u32, v: u32) -> u32;
            static fn crc32_u64_i64_0(crc_ul: u64, v: i64) -> u64 = "crc32_u64";
            static fn crc32_u64_u64_1(crc_ul: u64, v: u64) -> u64 = "crc32_u64";
            static fn crc32_u8(crc: u32, v: u8) -> u32;
            static fn get_IsSse42Supported() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+Intrinsics+X86+Sse4_2+SIDD")]
cordl_type! {
    #[il2cpp("Unity.Burst.Intrinsics", "X86/Sse4_2/SIDD")]
    enum X86_Sse4_2_SIDD: i32 {
        BIT_MASK = 0i32,
        UWORD_OPS = 1i32,
        SBYTE_OPS = 2i32,
        SWORD_OPS = 3i32,
        CMP_RANGES = 4i32,
        CMP_EQUAL_EACH = 8i32,
        CMP_EQUAL_ORDERED = 12i32,
        NEGATIVE_POLARITY = 16i32,
        MASKED_POSITIVE_POLARITY = 32i32,
        MASKED_NEGATIVE_POLARITY = 48i32,
        MOST_SIGNIFICANT = 64i32,
        ;
        CMP_EQUAL_ANY = BIT_MASK,
        LEAST_SIGNIFICANT = BIT_MASK,
        POSITIVE_POLARITY = BIT_MASK,
        UBYTE_OPS = BIT_MASK,
        UNIT_MASK = MOST_SIGNIFICANT,
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+Intrinsics+X86+Sse4_2+StrBoolArray")]
cordl_type! {
    #[il2cpp("Unity.Burst.Intrinsics", "X86/Sse4_2/StrBoolArray", feature = "Unity+Burst+Intrinsics+X86+Sse4_2+StrBoolArray")]
    struct X86_Sse4_2_StrBoolArray {
        fields {
            pub Bits: crate::Unity::Burst::Intrinsics::X86_Sse4_2_StrBoolArray__Bits_e__FixedBuffer,
        }
        types {
            #[cfg(feature = "Unity+Burst+Intrinsics+X86+Sse4_2+StrBoolArray+_Bits_e__FixedBuffer")]
            pub _Bits_e__FixedBuffer = crate::Unity::Burst::Intrinsics::X86_Sse4_2_StrBoolArray__Bits_e__FixedBuffer;
        }
        methods {
            inst fn GetBit(aindex: i32, bindex: i32) -> bool;
            inst fn SetBit(aindex: i32, bindex: i32, val: bool);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+Intrinsics+X86+Sse4_2+StrBoolArray+_Bits_e__FixedBuffer")]
cordl_type! {
    #[il2cpp("Unity.Burst.Intrinsics", "X86/Sse4_2/StrBoolArray/<Bits>e__FixedBuffer", feature = "Unity+Burst+Intrinsics+X86+Sse4_2+StrBoolArray+_Bits_e__FixedBuffer")]
    struct X86_Sse4_2_StrBoolArray__Bits_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u16,
            __cordl_padding: crate::__cordl::Padding<30, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+Intrinsics+X86+Ssse3")]
cordl_type! {
    #[il2cpp("Unity.Burst.Intrinsics", "X86/Ssse3", feature = "Unity+Burst+Intrinsics+X86+Ssse3")]
    class X86_Ssse3: __il::Il2CppObject {
        methods {
            static fn abs_epi16(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn abs_epi32(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn abs_epi8(a: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn alignr_epi8(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128, count: i32) -> crate::Unity::Burst::Intrinsics::v128;
            static fn get_IsSsse3Supported() -> bool;
            static fn hadd_epi16(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn hadd_epi32(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn hadds_epi16(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn hsub_epi16(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn hsub_epi32(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn hsubs_epi16(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn maddubs_epi16(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn mulhrs_epi16(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn shuffle_epi8(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn sign_epi16(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn sign_epi32(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
            static fn sign_epi8(a: crate::Unity::Burst::Intrinsics::v128, b: crate::Unity::Burst::Intrinsics::v128) -> crate::Unity::Burst::Intrinsics::v128;
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Mathematics+float3x4")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "float3x4", feature = "Unity+Mathematics+float3x4")]
    struct float3x4 {
        implements {
            crate::System::IEquatable_1<crate::Unity::Mathematics::float3x4>,
            crate::System::IFormattable,
        }
        fields {
            pub c0: crate::Unity::Mathematics::float3,
            pub c1: crate::Unity::Mathematics::float3,
            pub c2: crate::Unity::Mathematics::float3,
            pub c3: crate::Unity::Mathematics::float3,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(o: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_float3x4_0(rhs: crate::Unity::Mathematics::float3x4) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider1(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor__cordl_bool3(v: bool) = ".ctor";
            inst fn _ctor_bool3x4_4(v: crate::Unity::Mathematics::bool3x4) = ".ctor";
            inst fn _ctor_double3x4_10(v: crate::Unity::Mathematics::double3x4) = ".ctor";
            inst fn _ctor_f32_2(v: f32) = ".ctor";
            inst fn _ctor_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_1(m00: f32, m01: f32, m02: f32, m03: f32, m10: f32, m11: f32, m12: f32, m13: f32, m20: f32, m21: f32, m22: f32, m23: f32) = ".ctor";
            inst fn _ctor_f64_9(v: f64) = ".ctor";
            inst fn _ctor_float3_float3_float3_float3_0(c0: crate::Unity::Mathematics::float3, c1: crate::Unity::Mathematics::float3, c2: crate::Unity::Mathematics::float3, c3: crate::Unity::Mathematics::float3) = ".ctor";
            inst fn _ctor_i32_5(v: i32) = ".ctor";
            inst fn _ctor_int3x4_6(v: crate::Unity::Mathematics::int3x4) = ".ctor";
            inst fn _ctor_u32_7(v: u32) = ".ctor";
            inst fn _ctor_uint3x4_8(v: crate::Unity::Mathematics::uint3x4) = ".ctor";
            inst fn get_Item(index: i32) -> crate::Unity::Mathematics::float3 as __il::ByRefMut<crate::Unity::Mathematics::float3>;
            static fn op_Addition_f32_float3x4_2(lhs: f32, rhs: crate::Unity::Mathematics::float3x4) -> crate::Unity::Mathematics::float3x4 = "op_Addition";
            static fn op_Addition_float3x4_f32_1(lhs: crate::Unity::Mathematics::float3x4, rhs: f32) -> crate::Unity::Mathematics::float3x4 = "op_Addition";
            static fn op_Addition_float3x4_float3x4_0(lhs: crate::Unity::Mathematics::float3x4, rhs: crate::Unity::Mathematics::float3x4) -> crate::Unity::Mathematics::float3x4 = "op_Addition";
            static fn op_Decrement(val: crate::Unity::Mathematics::float3x4) -> crate::Unity::Mathematics::float3x4;
            static fn op_Division_f32_float3x4_2(lhs: f32, rhs: crate::Unity::Mathematics::float3x4) -> crate::Unity::Mathematics::float3x4 = "op_Division";
            static fn op_Division_float3x4_f32_1(lhs: crate::Unity::Mathematics::float3x4, rhs: f32) -> crate::Unity::Mathematics::float3x4 = "op_Division";
            static fn op_Division_float3x4_float3x4_0(lhs: crate::Unity::Mathematics::float3x4, rhs: crate::Unity::Mathematics::float3x4) -> crate::Unity::Mathematics::float3x4 = "op_Division";
            static fn op_Equality_f32_float3x4_2(lhs: f32, rhs: crate::Unity::Mathematics::float3x4) -> crate::Unity::Mathematics::bool3x4 = "op_Equality";
            static fn op_Equality_float3x4_f32_1(lhs: crate::Unity::Mathematics::float3x4, rhs: f32) -> crate::Unity::Mathematics::bool3x4 = "op_Equality";
            static fn op_Equality_float3x4_float3x4_0(lhs: crate::Unity::Mathematics::float3x4, rhs: crate::Unity::Mathematics::float3x4) -> crate::Unity::Mathematics::bool3x4 = "op_Equality";
            static fn op_Explicit__cordl_bool0(v: bool) -> crate::Unity::Mathematics::float3x4 = "op_Explicit";
            static fn op_Explicit_bool3x4_1(v: crate::Unity::Mathematics::bool3x4) -> crate::Unity::Mathematics::float3x4 = "op_Explicit";
            static fn op_Explicit_double3x4_3(v: crate::Unity::Mathematics::double3x4) -> crate::Unity::Mathematics::float3x4 = "op_Explicit";
            static fn op_Explicit_f64_2(v: f64) -> crate::Unity::Mathematics::float3x4 = "op_Explicit";
            static fn op_GreaterThanOrEqual_f32_float3x4_2(lhs: f32, rhs: crate::Unity::Mathematics::float3x4) -> crate::Unity::Mathematics::bool3x4 = "op_GreaterThanOrEqual";
            static fn op_GreaterThanOrEqual_float3x4_f32_1(lhs: crate::Unity::Mathematics::float3x4, rhs: f32) -> crate::Unity::Mathematics::bool3x4 = "op_GreaterThanOrEqual";
            static fn op_GreaterThanOrEqual_float3x4_float3x4_0(lhs: crate::Unity::Mathematics::float3x4, rhs: crate::Unity::Mathematics::float3x4) -> crate::Unity::Mathematics::bool3x4 = "op_GreaterThanOrEqual";
            static fn op_GreaterThan_f32_float3x4_2(lhs: f32, rhs: crate::Unity::Mathematics::float3x4) -> crate::Unity::Mathematics::bool3x4 = "op_GreaterThan";
            static fn op_GreaterThan_float3x4_f32_1(lhs: crate::Unity::Mathematics::float3x4, rhs: f32) -> crate::Unity::Mathematics::bool3x4 = "op_GreaterThan";
            static fn op_GreaterThan_float3x4_float3x4_0(lhs: crate::Unity::Mathematics::float3x4, rhs: crate::Unity::Mathematics::float3x4) -> crate::Unity::Mathematics::bool3x4 = "op_GreaterThan";
            static fn op_Implicit_f32_0(v: f32) -> crate::Unity::Mathematics::float3x4 = "op_Implicit";
            static fn op_Implicit_i32_1(v: i32) -> crate::Unity::Mathematics::float3x4 = "op_Implicit";
            static fn op_Implicit_int3x4_2(v: crate::Unity::Mathematics::int3x4) -> crate::Unity::Mathematics::float3x4 = "op_Implicit";
            static fn op_Implicit_u32_3(v: u32) -> crate::Unity::Mathematics::float3x4 = "op_Implicit";
            static fn op_Implicit_uint3x4_4(v: crate::Unity::Mathematics::uint3x4) -> crate::Unity::Mathematics::float3x4 = "op_Implicit";
            static fn op_Increment(val: crate::Unity::Mathematics::float3x4) -> crate::Unity::Mathematics::float3x4;
            static fn op_Inequality_f32_float3x4_2(lhs: f32, rhs: crate::Unity::Mathematics::float3x4) -> crate::Unity::Mathematics::bool3x4 = "op_Inequality";
            static fn op_Inequality_float3x4_f32_1(lhs: crate::Unity::Mathematics::float3x4, rhs: f32) -> crate::Unity::Mathematics::bool3x4 = "op_Inequality";
            static fn op_Inequality_float3x4_float3x4_0(lhs: crate::Unity::Mathematics::float3x4, rhs: crate::Unity::Mathematics::float3x4) -> crate::Unity::Mathematics::bool3x4 = "op_Inequality";
            static fn op_LessThanOrEqual_f32_float3x4_2(lhs: f32, rhs: crate::Unity::Mathematics::float3x4) -> crate::Unity::Mathematics::bool3x4 = "op_LessThanOrEqual";
            static fn op_LessThanOrEqual_float3x4_f32_1(lhs: crate::Unity::Mathematics::float3x4, rhs: f32) -> crate::Unity::Mathematics::bool3x4 = "op_LessThanOrEqual";
            static fn op_LessThanOrEqual_float3x4_float3x4_0(lhs: crate::Unity::Mathematics::float3x4, rhs: crate::Unity::Mathematics::float3x4) -> crate::Unity::Mathematics::bool3x4 = "op_LessThanOrEqual";
            static fn op_LessThan_f32_float3x4_2(lhs: f32, rhs: crate::Unity::Mathematics::float3x4) -> crate::Unity::Mathematics::bool3x4 = "op_LessThan";
            static fn op_LessThan_float3x4_f32_1(lhs: crate::Unity::Mathematics::float3x4, rhs: f32) -> crate::Unity::Mathematics::bool3x4 = "op_LessThan";
            static fn op_LessThan_float3x4_float3x4_0(lhs: crate::Unity::Mathematics::float3x4, rhs: crate::Unity::Mathematics::float3x4) -> crate::Unity::Mathematics::bool3x4 = "op_LessThan";
            static fn op_Modulus_f32_float3x4_2(lhs: f32, rhs: crate::Unity::Mathematics::float3x4) -> crate::Unity::Mathematics::float3x4 = "op_Modulus";
            static fn op_Modulus_float3x4_f32_1(lhs: crate::Unity::Mathematics::float3x4, rhs: f32) -> crate::Unity::Mathematics::float3x4 = "op_Modulus";
            static fn op_Modulus_float3x4_float3x4_0(lhs: crate::Unity::Mathematics::float3x4, rhs: crate::Unity::Mathematics::float3x4) -> crate::Unity::Mathematics::float3x4 = "op_Modulus";
            static fn op_Multiply_f32_float3x4_2(lhs: f32, rhs: crate::Unity::Mathematics::float3x4) -> crate::Unity::Mathematics::float3x4 = "op_Multiply";
            static fn op_Multiply_float3x4_f32_1(lhs: crate::Unity::Mathematics::float3x4, rhs: f32) -> crate::Unity::Mathematics::float3x4 = "op_Multiply";
            static fn op_Multiply_float3x4_float3x4_0(lhs: crate::Unity::Mathematics::float3x4, rhs: crate::Unity::Mathematics::float3x4) -> crate::Unity::Mathematics::float3x4 = "op_Multiply";
            static fn op_Subtraction_f32_float3x4_2(lhs: f32, rhs: crate::Unity::Mathematics::float3x4) -> crate::Unity::Mathematics::float3x4 = "op_Subtraction";
            static fn op_Subtraction_float3x4_f32_1(lhs: crate::Unity::Mathematics::float3x4, rhs: f32) -> crate::Unity::Mathematics::float3x4 = "op_Subtraction";
            static fn op_Subtraction_float3x4_float3x4_0(lhs: crate::Unity::Mathematics::float3x4, rhs: crate::Unity::Mathematics::float3x4) -> crate::Unity::Mathematics::float3x4 = "op_Subtraction";
            static fn op_UnaryNegation(val: crate::Unity::Mathematics::float3x4) -> crate::Unity::Mathematics::float3x4;
            static fn op_UnaryPlus(val: crate::Unity::Mathematics::float3x4) -> crate::Unity::Mathematics::float3x4;
        }
    }
}

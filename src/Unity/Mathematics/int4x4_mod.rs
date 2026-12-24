use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Mathematics+int4x4")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "int4x4", feature = "Unity+Mathematics+int4x4")]
    struct int4x4 {
        implements {
            crate::System::IEquatable_1<crate::Unity::Mathematics::int4x4>,
            crate::System::IFormattable,
        }
        fields {
            pub c0: crate::Unity::Mathematics::int4,
            pub c1: crate::Unity::Mathematics::int4,
            pub c2: crate::Unity::Mathematics::int4,
            pub c3: crate::Unity::Mathematics::int4,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(o: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_int4x4_0(rhs: crate::Unity::Mathematics::int4x4) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider1(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor__cordl_bool3(v: bool) = ".ctor";
            inst fn _ctor_bool4x4_4(v: crate::Unity::Mathematics::bool4x4) = ".ctor";
            inst fn _ctor_double4x4_10(v: crate::Unity::Mathematics::double4x4) = ".ctor";
            inst fn _ctor_f32_7(v: f32) = ".ctor";
            inst fn _ctor_f64_9(v: f64) = ".ctor";
            inst fn _ctor_float4x4_8(v: crate::Unity::Mathematics::float4x4) = ".ctor";
            inst fn _ctor_i32_2(v: i32) = ".ctor";
            inst fn _ctor_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_1(m00: i32, m01: i32, m02: i32, m03: i32, m10: i32, m11: i32, m12: i32, m13: i32, m20: i32, m21: i32, m22: i32, m23: i32, m30: i32, m31: i32, m32: i32, m33: i32) = ".ctor";
            inst fn _ctor_int4_int4_int4_int4_0(c0: crate::Unity::Mathematics::int4, c1: crate::Unity::Mathematics::int4, c2: crate::Unity::Mathematics::int4, c3: crate::Unity::Mathematics::int4) = ".ctor";
            inst fn _ctor_u32_5(v: u32) = ".ctor";
            inst fn _ctor_uint4x4_6(v: crate::Unity::Mathematics::uint4x4) = ".ctor";
            inst fn get_Item(index: i32) -> crate::Unity::Mathematics::int4 as __il::ByRefMut<crate::Unity::Mathematics::int4>;
            static fn op_Addition_i32_int4x4_2(lhs: i32, rhs: crate::Unity::Mathematics::int4x4) -> crate::Unity::Mathematics::int4x4 = "op_Addition";
            static fn op_Addition_int4x4_i32_1(lhs: crate::Unity::Mathematics::int4x4, rhs: i32) -> crate::Unity::Mathematics::int4x4 = "op_Addition";
            static fn op_Addition_int4x4_int4x4_0(lhs: crate::Unity::Mathematics::int4x4, rhs: crate::Unity::Mathematics::int4x4) -> crate::Unity::Mathematics::int4x4 = "op_Addition";
            static fn op_BitwiseAnd_i32_int4x4_2(lhs: i32, rhs: crate::Unity::Mathematics::int4x4) -> crate::Unity::Mathematics::int4x4 = "op_BitwiseAnd";
            static fn op_BitwiseAnd_int4x4_i32_1(lhs: crate::Unity::Mathematics::int4x4, rhs: i32) -> crate::Unity::Mathematics::int4x4 = "op_BitwiseAnd";
            static fn op_BitwiseAnd_int4x4_int4x4_0(lhs: crate::Unity::Mathematics::int4x4, rhs: crate::Unity::Mathematics::int4x4) -> crate::Unity::Mathematics::int4x4 = "op_BitwiseAnd";
            static fn op_BitwiseOr_i32_int4x4_2(lhs: i32, rhs: crate::Unity::Mathematics::int4x4) -> crate::Unity::Mathematics::int4x4 = "op_BitwiseOr";
            static fn op_BitwiseOr_int4x4_i32_1(lhs: crate::Unity::Mathematics::int4x4, rhs: i32) -> crate::Unity::Mathematics::int4x4 = "op_BitwiseOr";
            static fn op_BitwiseOr_int4x4_int4x4_0(lhs: crate::Unity::Mathematics::int4x4, rhs: crate::Unity::Mathematics::int4x4) -> crate::Unity::Mathematics::int4x4 = "op_BitwiseOr";
            static fn op_Decrement(val: crate::Unity::Mathematics::int4x4) -> crate::Unity::Mathematics::int4x4;
            static fn op_Division_i32_int4x4_2(lhs: i32, rhs: crate::Unity::Mathematics::int4x4) -> crate::Unity::Mathematics::int4x4 = "op_Division";
            static fn op_Division_int4x4_i32_1(lhs: crate::Unity::Mathematics::int4x4, rhs: i32) -> crate::Unity::Mathematics::int4x4 = "op_Division";
            static fn op_Division_int4x4_int4x4_0(lhs: crate::Unity::Mathematics::int4x4, rhs: crate::Unity::Mathematics::int4x4) -> crate::Unity::Mathematics::int4x4 = "op_Division";
            static fn op_Equality_i32_int4x4_2(lhs: i32, rhs: crate::Unity::Mathematics::int4x4) -> crate::Unity::Mathematics::bool4x4 = "op_Equality";
            static fn op_Equality_int4x4_i32_1(lhs: crate::Unity::Mathematics::int4x4, rhs: i32) -> crate::Unity::Mathematics::bool4x4 = "op_Equality";
            static fn op_Equality_int4x4_int4x4_0(lhs: crate::Unity::Mathematics::int4x4, rhs: crate::Unity::Mathematics::int4x4) -> crate::Unity::Mathematics::bool4x4 = "op_Equality";
            static fn op_ExclusiveOr_i32_int4x4_2(lhs: i32, rhs: crate::Unity::Mathematics::int4x4) -> crate::Unity::Mathematics::int4x4 = "op_ExclusiveOr";
            static fn op_ExclusiveOr_int4x4_i32_1(lhs: crate::Unity::Mathematics::int4x4, rhs: i32) -> crate::Unity::Mathematics::int4x4 = "op_ExclusiveOr";
            static fn op_ExclusiveOr_int4x4_int4x4_0(lhs: crate::Unity::Mathematics::int4x4, rhs: crate::Unity::Mathematics::int4x4) -> crate::Unity::Mathematics::int4x4 = "op_ExclusiveOr";
            static fn op_Explicit__cordl_bool0(v: bool) -> crate::Unity::Mathematics::int4x4 = "op_Explicit";
            static fn op_Explicit_bool4x4_1(v: crate::Unity::Mathematics::bool4x4) -> crate::Unity::Mathematics::int4x4 = "op_Explicit";
            static fn op_Explicit_double4x4_7(v: crate::Unity::Mathematics::double4x4) -> crate::Unity::Mathematics::int4x4 = "op_Explicit";
            static fn op_Explicit_f32_4(v: f32) -> crate::Unity::Mathematics::int4x4 = "op_Explicit";
            static fn op_Explicit_f64_6(v: f64) -> crate::Unity::Mathematics::int4x4 = "op_Explicit";
            static fn op_Explicit_float4x4_5(v: crate::Unity::Mathematics::float4x4) -> crate::Unity::Mathematics::int4x4 = "op_Explicit";
            static fn op_Explicit_u32_2(v: u32) -> crate::Unity::Mathematics::int4x4 = "op_Explicit";
            static fn op_Explicit_uint4x4_3(v: crate::Unity::Mathematics::uint4x4) -> crate::Unity::Mathematics::int4x4 = "op_Explicit";
            static fn op_GreaterThanOrEqual_i32_int4x4_2(lhs: i32, rhs: crate::Unity::Mathematics::int4x4) -> crate::Unity::Mathematics::bool4x4 = "op_GreaterThanOrEqual";
            static fn op_GreaterThanOrEqual_int4x4_i32_1(lhs: crate::Unity::Mathematics::int4x4, rhs: i32) -> crate::Unity::Mathematics::bool4x4 = "op_GreaterThanOrEqual";
            static fn op_GreaterThanOrEqual_int4x4_int4x4_0(lhs: crate::Unity::Mathematics::int4x4, rhs: crate::Unity::Mathematics::int4x4) -> crate::Unity::Mathematics::bool4x4 = "op_GreaterThanOrEqual";
            static fn op_GreaterThan_i32_int4x4_2(lhs: i32, rhs: crate::Unity::Mathematics::int4x4) -> crate::Unity::Mathematics::bool4x4 = "op_GreaterThan";
            static fn op_GreaterThan_int4x4_i32_1(lhs: crate::Unity::Mathematics::int4x4, rhs: i32) -> crate::Unity::Mathematics::bool4x4 = "op_GreaterThan";
            static fn op_GreaterThan_int4x4_int4x4_0(lhs: crate::Unity::Mathematics::int4x4, rhs: crate::Unity::Mathematics::int4x4) -> crate::Unity::Mathematics::bool4x4 = "op_GreaterThan";
            static fn op_Implicit(v: i32) -> crate::Unity::Mathematics::int4x4;
            static fn op_Increment(val: crate::Unity::Mathematics::int4x4) -> crate::Unity::Mathematics::int4x4;
            static fn op_Inequality_i32_int4x4_2(lhs: i32, rhs: crate::Unity::Mathematics::int4x4) -> crate::Unity::Mathematics::bool4x4 = "op_Inequality";
            static fn op_Inequality_int4x4_i32_1(lhs: crate::Unity::Mathematics::int4x4, rhs: i32) -> crate::Unity::Mathematics::bool4x4 = "op_Inequality";
            static fn op_Inequality_int4x4_int4x4_0(lhs: crate::Unity::Mathematics::int4x4, rhs: crate::Unity::Mathematics::int4x4) -> crate::Unity::Mathematics::bool4x4 = "op_Inequality";
            static fn op_LeftShift(x: crate::Unity::Mathematics::int4x4, n: i32) -> crate::Unity::Mathematics::int4x4;
            static fn op_LessThanOrEqual_i32_int4x4_2(lhs: i32, rhs: crate::Unity::Mathematics::int4x4) -> crate::Unity::Mathematics::bool4x4 = "op_LessThanOrEqual";
            static fn op_LessThanOrEqual_int4x4_i32_1(lhs: crate::Unity::Mathematics::int4x4, rhs: i32) -> crate::Unity::Mathematics::bool4x4 = "op_LessThanOrEqual";
            static fn op_LessThanOrEqual_int4x4_int4x4_0(lhs: crate::Unity::Mathematics::int4x4, rhs: crate::Unity::Mathematics::int4x4) -> crate::Unity::Mathematics::bool4x4 = "op_LessThanOrEqual";
            static fn op_LessThan_i32_int4x4_2(lhs: i32, rhs: crate::Unity::Mathematics::int4x4) -> crate::Unity::Mathematics::bool4x4 = "op_LessThan";
            static fn op_LessThan_int4x4_i32_1(lhs: crate::Unity::Mathematics::int4x4, rhs: i32) -> crate::Unity::Mathematics::bool4x4 = "op_LessThan";
            static fn op_LessThan_int4x4_int4x4_0(lhs: crate::Unity::Mathematics::int4x4, rhs: crate::Unity::Mathematics::int4x4) -> crate::Unity::Mathematics::bool4x4 = "op_LessThan";
            static fn op_Modulus_i32_int4x4_2(lhs: i32, rhs: crate::Unity::Mathematics::int4x4) -> crate::Unity::Mathematics::int4x4 = "op_Modulus";
            static fn op_Modulus_int4x4_i32_1(lhs: crate::Unity::Mathematics::int4x4, rhs: i32) -> crate::Unity::Mathematics::int4x4 = "op_Modulus";
            static fn op_Modulus_int4x4_int4x4_0(lhs: crate::Unity::Mathematics::int4x4, rhs: crate::Unity::Mathematics::int4x4) -> crate::Unity::Mathematics::int4x4 = "op_Modulus";
            static fn op_Multiply_i32_int4x4_2(lhs: i32, rhs: crate::Unity::Mathematics::int4x4) -> crate::Unity::Mathematics::int4x4 = "op_Multiply";
            static fn op_Multiply_int4x4_i32_1(lhs: crate::Unity::Mathematics::int4x4, rhs: i32) -> crate::Unity::Mathematics::int4x4 = "op_Multiply";
            static fn op_Multiply_int4x4_int4x4_0(lhs: crate::Unity::Mathematics::int4x4, rhs: crate::Unity::Mathematics::int4x4) -> crate::Unity::Mathematics::int4x4 = "op_Multiply";
            static fn op_OnesComplement(val: crate::Unity::Mathematics::int4x4) -> crate::Unity::Mathematics::int4x4;
            static fn op_RightShift(x: crate::Unity::Mathematics::int4x4, n: i32) -> crate::Unity::Mathematics::int4x4;
            static fn op_Subtraction_i32_int4x4_2(lhs: i32, rhs: crate::Unity::Mathematics::int4x4) -> crate::Unity::Mathematics::int4x4 = "op_Subtraction";
            static fn op_Subtraction_int4x4_i32_1(lhs: crate::Unity::Mathematics::int4x4, rhs: i32) -> crate::Unity::Mathematics::int4x4 = "op_Subtraction";
            static fn op_Subtraction_int4x4_int4x4_0(lhs: crate::Unity::Mathematics::int4x4, rhs: crate::Unity::Mathematics::int4x4) -> crate::Unity::Mathematics::int4x4 = "op_Subtraction";
            static fn op_UnaryNegation(val: crate::Unity::Mathematics::int4x4) -> crate::Unity::Mathematics::int4x4;
            static fn op_UnaryPlus(val: crate::Unity::Mathematics::int4x4) -> crate::Unity::Mathematics::int4x4;
        }
    }
}

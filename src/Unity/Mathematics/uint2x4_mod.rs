use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Mathematics+uint2x4")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "uint2x4", feature = "Unity+Mathematics+uint2x4")]
    struct uint2x4 {
        implements {
            crate::System::IEquatable_1<crate::Unity::Mathematics::uint2x4>,
            crate::System::IFormattable,
        }
        fields {
            pub c0: crate::Unity::Mathematics::uint2,
            pub c1: crate::Unity::Mathematics::uint2,
            pub c2: crate::Unity::Mathematics::uint2,
            pub c3: crate::Unity::Mathematics::uint2,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(o: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_uint2x4_0(rhs: crate::Unity::Mathematics::uint2x4) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider1(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor__cordl_bool3(v: bool) = ".ctor";
            inst fn _ctor_bool2x4_4(v: crate::Unity::Mathematics::bool2x4) = ".ctor";
            inst fn _ctor_double2x4_10(v: crate::Unity::Mathematics::double2x4) = ".ctor";
            inst fn _ctor_f32_7(v: f32) = ".ctor";
            inst fn _ctor_f64_9(v: f64) = ".ctor";
            inst fn _ctor_float2x4_8(v: crate::Unity::Mathematics::float2x4) = ".ctor";
            inst fn _ctor_i32_5(v: i32) = ".ctor";
            inst fn _ctor_int2x4_6(v: crate::Unity::Mathematics::int2x4) = ".ctor";
            inst fn _ctor_u32_2(v: u32) = ".ctor";
            inst fn _ctor_u32_u32_u32_u32_u32_u32_u32_u32_1(m00: u32, m01: u32, m02: u32, m03: u32, m10: u32, m11: u32, m12: u32, m13: u32) = ".ctor";
            inst fn _ctor_uint2_uint2_uint2_uint2_0(c0: crate::Unity::Mathematics::uint2, c1: crate::Unity::Mathematics::uint2, c2: crate::Unity::Mathematics::uint2, c3: crate::Unity::Mathematics::uint2) = ".ctor";
            inst fn get_Item(index: i32) -> crate::Unity::Mathematics::uint2 as __il::ByRefMut<crate::Unity::Mathematics::uint2>;
            static fn op_Addition_u32_uint2x4_2(lhs: u32, rhs: crate::Unity::Mathematics::uint2x4) -> crate::Unity::Mathematics::uint2x4 = "op_Addition";
            static fn op_Addition_uint2x4_u32_1(lhs: crate::Unity::Mathematics::uint2x4, rhs: u32) -> crate::Unity::Mathematics::uint2x4 = "op_Addition";
            static fn op_Addition_uint2x4_uint2x4_0(lhs: crate::Unity::Mathematics::uint2x4, rhs: crate::Unity::Mathematics::uint2x4) -> crate::Unity::Mathematics::uint2x4 = "op_Addition";
            static fn op_BitwiseAnd_u32_uint2x4_2(lhs: u32, rhs: crate::Unity::Mathematics::uint2x4) -> crate::Unity::Mathematics::uint2x4 = "op_BitwiseAnd";
            static fn op_BitwiseAnd_uint2x4_u32_1(lhs: crate::Unity::Mathematics::uint2x4, rhs: u32) -> crate::Unity::Mathematics::uint2x4 = "op_BitwiseAnd";
            static fn op_BitwiseAnd_uint2x4_uint2x4_0(lhs: crate::Unity::Mathematics::uint2x4, rhs: crate::Unity::Mathematics::uint2x4) -> crate::Unity::Mathematics::uint2x4 = "op_BitwiseAnd";
            static fn op_BitwiseOr_u32_uint2x4_2(lhs: u32, rhs: crate::Unity::Mathematics::uint2x4) -> crate::Unity::Mathematics::uint2x4 = "op_BitwiseOr";
            static fn op_BitwiseOr_uint2x4_u32_1(lhs: crate::Unity::Mathematics::uint2x4, rhs: u32) -> crate::Unity::Mathematics::uint2x4 = "op_BitwiseOr";
            static fn op_BitwiseOr_uint2x4_uint2x4_0(lhs: crate::Unity::Mathematics::uint2x4, rhs: crate::Unity::Mathematics::uint2x4) -> crate::Unity::Mathematics::uint2x4 = "op_BitwiseOr";
            static fn op_Decrement(val: crate::Unity::Mathematics::uint2x4) -> crate::Unity::Mathematics::uint2x4;
            static fn op_Division_u32_uint2x4_2(lhs: u32, rhs: crate::Unity::Mathematics::uint2x4) -> crate::Unity::Mathematics::uint2x4 = "op_Division";
            static fn op_Division_uint2x4_u32_1(lhs: crate::Unity::Mathematics::uint2x4, rhs: u32) -> crate::Unity::Mathematics::uint2x4 = "op_Division";
            static fn op_Division_uint2x4_uint2x4_0(lhs: crate::Unity::Mathematics::uint2x4, rhs: crate::Unity::Mathematics::uint2x4) -> crate::Unity::Mathematics::uint2x4 = "op_Division";
            static fn op_Equality_u32_uint2x4_2(lhs: u32, rhs: crate::Unity::Mathematics::uint2x4) -> crate::Unity::Mathematics::bool2x4 = "op_Equality";
            static fn op_Equality_uint2x4_u32_1(lhs: crate::Unity::Mathematics::uint2x4, rhs: u32) -> crate::Unity::Mathematics::bool2x4 = "op_Equality";
            static fn op_Equality_uint2x4_uint2x4_0(lhs: crate::Unity::Mathematics::uint2x4, rhs: crate::Unity::Mathematics::uint2x4) -> crate::Unity::Mathematics::bool2x4 = "op_Equality";
            static fn op_ExclusiveOr_u32_uint2x4_2(lhs: u32, rhs: crate::Unity::Mathematics::uint2x4) -> crate::Unity::Mathematics::uint2x4 = "op_ExclusiveOr";
            static fn op_ExclusiveOr_uint2x4_u32_1(lhs: crate::Unity::Mathematics::uint2x4, rhs: u32) -> crate::Unity::Mathematics::uint2x4 = "op_ExclusiveOr";
            static fn op_ExclusiveOr_uint2x4_uint2x4_0(lhs: crate::Unity::Mathematics::uint2x4, rhs: crate::Unity::Mathematics::uint2x4) -> crate::Unity::Mathematics::uint2x4 = "op_ExclusiveOr";
            static fn op_Explicit__cordl_bool0(v: bool) -> crate::Unity::Mathematics::uint2x4 = "op_Explicit";
            static fn op_Explicit_bool2x4_1(v: crate::Unity::Mathematics::bool2x4) -> crate::Unity::Mathematics::uint2x4 = "op_Explicit";
            static fn op_Explicit_double2x4_7(v: crate::Unity::Mathematics::double2x4) -> crate::Unity::Mathematics::uint2x4 = "op_Explicit";
            static fn op_Explicit_f32_4(v: f32) -> crate::Unity::Mathematics::uint2x4 = "op_Explicit";
            static fn op_Explicit_f64_6(v: f64) -> crate::Unity::Mathematics::uint2x4 = "op_Explicit";
            static fn op_Explicit_float2x4_5(v: crate::Unity::Mathematics::float2x4) -> crate::Unity::Mathematics::uint2x4 = "op_Explicit";
            static fn op_Explicit_i32_2(v: i32) -> crate::Unity::Mathematics::uint2x4 = "op_Explicit";
            static fn op_Explicit_int2x4_3(v: crate::Unity::Mathematics::int2x4) -> crate::Unity::Mathematics::uint2x4 = "op_Explicit";
            static fn op_GreaterThanOrEqual_u32_uint2x4_2(lhs: u32, rhs: crate::Unity::Mathematics::uint2x4) -> crate::Unity::Mathematics::bool2x4 = "op_GreaterThanOrEqual";
            static fn op_GreaterThanOrEqual_uint2x4_u32_1(lhs: crate::Unity::Mathematics::uint2x4, rhs: u32) -> crate::Unity::Mathematics::bool2x4 = "op_GreaterThanOrEqual";
            static fn op_GreaterThanOrEqual_uint2x4_uint2x4_0(lhs: crate::Unity::Mathematics::uint2x4, rhs: crate::Unity::Mathematics::uint2x4) -> crate::Unity::Mathematics::bool2x4 = "op_GreaterThanOrEqual";
            static fn op_GreaterThan_u32_uint2x4_2(lhs: u32, rhs: crate::Unity::Mathematics::uint2x4) -> crate::Unity::Mathematics::bool2x4 = "op_GreaterThan";
            static fn op_GreaterThan_uint2x4_u32_1(lhs: crate::Unity::Mathematics::uint2x4, rhs: u32) -> crate::Unity::Mathematics::bool2x4 = "op_GreaterThan";
            static fn op_GreaterThan_uint2x4_uint2x4_0(lhs: crate::Unity::Mathematics::uint2x4, rhs: crate::Unity::Mathematics::uint2x4) -> crate::Unity::Mathematics::bool2x4 = "op_GreaterThan";
            static fn op_Implicit(v: u32) -> crate::Unity::Mathematics::uint2x4;
            static fn op_Increment(val: crate::Unity::Mathematics::uint2x4) -> crate::Unity::Mathematics::uint2x4;
            static fn op_Inequality_u32_uint2x4_2(lhs: u32, rhs: crate::Unity::Mathematics::uint2x4) -> crate::Unity::Mathematics::bool2x4 = "op_Inequality";
            static fn op_Inequality_uint2x4_u32_1(lhs: crate::Unity::Mathematics::uint2x4, rhs: u32) -> crate::Unity::Mathematics::bool2x4 = "op_Inequality";
            static fn op_Inequality_uint2x4_uint2x4_0(lhs: crate::Unity::Mathematics::uint2x4, rhs: crate::Unity::Mathematics::uint2x4) -> crate::Unity::Mathematics::bool2x4 = "op_Inequality";
            static fn op_LeftShift(x: crate::Unity::Mathematics::uint2x4, n: i32) -> crate::Unity::Mathematics::uint2x4;
            static fn op_LessThanOrEqual_u32_uint2x4_2(lhs: u32, rhs: crate::Unity::Mathematics::uint2x4) -> crate::Unity::Mathematics::bool2x4 = "op_LessThanOrEqual";
            static fn op_LessThanOrEqual_uint2x4_u32_1(lhs: crate::Unity::Mathematics::uint2x4, rhs: u32) -> crate::Unity::Mathematics::bool2x4 = "op_LessThanOrEqual";
            static fn op_LessThanOrEqual_uint2x4_uint2x4_0(lhs: crate::Unity::Mathematics::uint2x4, rhs: crate::Unity::Mathematics::uint2x4) -> crate::Unity::Mathematics::bool2x4 = "op_LessThanOrEqual";
            static fn op_LessThan_u32_uint2x4_2(lhs: u32, rhs: crate::Unity::Mathematics::uint2x4) -> crate::Unity::Mathematics::bool2x4 = "op_LessThan";
            static fn op_LessThan_uint2x4_u32_1(lhs: crate::Unity::Mathematics::uint2x4, rhs: u32) -> crate::Unity::Mathematics::bool2x4 = "op_LessThan";
            static fn op_LessThan_uint2x4_uint2x4_0(lhs: crate::Unity::Mathematics::uint2x4, rhs: crate::Unity::Mathematics::uint2x4) -> crate::Unity::Mathematics::bool2x4 = "op_LessThan";
            static fn op_Modulus_u32_uint2x4_2(lhs: u32, rhs: crate::Unity::Mathematics::uint2x4) -> crate::Unity::Mathematics::uint2x4 = "op_Modulus";
            static fn op_Modulus_uint2x4_u32_1(lhs: crate::Unity::Mathematics::uint2x4, rhs: u32) -> crate::Unity::Mathematics::uint2x4 = "op_Modulus";
            static fn op_Modulus_uint2x4_uint2x4_0(lhs: crate::Unity::Mathematics::uint2x4, rhs: crate::Unity::Mathematics::uint2x4) -> crate::Unity::Mathematics::uint2x4 = "op_Modulus";
            static fn op_Multiply_u32_uint2x4_2(lhs: u32, rhs: crate::Unity::Mathematics::uint2x4) -> crate::Unity::Mathematics::uint2x4 = "op_Multiply";
            static fn op_Multiply_uint2x4_u32_1(lhs: crate::Unity::Mathematics::uint2x4, rhs: u32) -> crate::Unity::Mathematics::uint2x4 = "op_Multiply";
            static fn op_Multiply_uint2x4_uint2x4_0(lhs: crate::Unity::Mathematics::uint2x4, rhs: crate::Unity::Mathematics::uint2x4) -> crate::Unity::Mathematics::uint2x4 = "op_Multiply";
            static fn op_OnesComplement(val: crate::Unity::Mathematics::uint2x4) -> crate::Unity::Mathematics::uint2x4;
            static fn op_RightShift(x: crate::Unity::Mathematics::uint2x4, n: i32) -> crate::Unity::Mathematics::uint2x4;
            static fn op_Subtraction_u32_uint2x4_2(lhs: u32, rhs: crate::Unity::Mathematics::uint2x4) -> crate::Unity::Mathematics::uint2x4 = "op_Subtraction";
            static fn op_Subtraction_uint2x4_u32_1(lhs: crate::Unity::Mathematics::uint2x4, rhs: u32) -> crate::Unity::Mathematics::uint2x4 = "op_Subtraction";
            static fn op_Subtraction_uint2x4_uint2x4_0(lhs: crate::Unity::Mathematics::uint2x4, rhs: crate::Unity::Mathematics::uint2x4) -> crate::Unity::Mathematics::uint2x4 = "op_Subtraction";
            static fn op_UnaryNegation(val: crate::Unity::Mathematics::uint2x4) -> crate::Unity::Mathematics::uint2x4;
            static fn op_UnaryPlus(val: crate::Unity::Mathematics::uint2x4) -> crate::Unity::Mathematics::uint2x4;
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Mathematics+double4x2")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "double4x2", feature = "Unity+Mathematics+double4x2")]
    struct double4x2 {
        implements {
            crate::System::IEquatable_1<crate::Unity::Mathematics::double4x2>,
            crate::System::IFormattable,
        }
        fields {
            pub c0: crate::Unity::Mathematics::double4,
            pub c1: crate::Unity::Mathematics::double4,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(o: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_double4x2_0(rhs: crate::Unity::Mathematics::double4x2) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider1(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor__cordl_bool3(v: bool) = ".ctor";
            inst fn _ctor_bool4x2_4(v: crate::Unity::Mathematics::bool4x2) = ".ctor";
            inst fn _ctor_double4_double4_0(c0: crate::Unity::Mathematics::double4, c1: crate::Unity::Mathematics::double4) = ".ctor";
            inst fn _ctor_f32_9(v: f32) = ".ctor";
            inst fn _ctor_f64_2(v: f64) = ".ctor";
            inst fn _ctor_f64_f64_f64_f64_f64_f64_f64_f64_1(m00: f64, m01: f64, m10: f64, m11: f64, m20: f64, m21: f64, m30: f64, m31: f64) = ".ctor";
            inst fn _ctor_float4x2_10(v: crate::Unity::Mathematics::float4x2) = ".ctor";
            inst fn _ctor_i32_5(v: i32) = ".ctor";
            inst fn _ctor_int4x2_6(v: crate::Unity::Mathematics::int4x2) = ".ctor";
            inst fn _ctor_u32_7(v: u32) = ".ctor";
            inst fn _ctor_uint4x2_8(v: crate::Unity::Mathematics::uint4x2) = ".ctor";
            inst fn get_Item(index: i32) -> crate::Unity::Mathematics::double4 as __il::ByRefMut<crate::Unity::Mathematics::double4>;
            static fn op_Addition_double4x2_double4x2_0(lhs: crate::Unity::Mathematics::double4x2, rhs: crate::Unity::Mathematics::double4x2) -> crate::Unity::Mathematics::double4x2 = "op_Addition";
            static fn op_Addition_double4x2_f64_1(lhs: crate::Unity::Mathematics::double4x2, rhs: f64) -> crate::Unity::Mathematics::double4x2 = "op_Addition";
            static fn op_Addition_f64_double4x2_2(lhs: f64, rhs: crate::Unity::Mathematics::double4x2) -> crate::Unity::Mathematics::double4x2 = "op_Addition";
            static fn op_Decrement(val: crate::Unity::Mathematics::double4x2) -> crate::Unity::Mathematics::double4x2;
            static fn op_Division_double4x2_double4x2_0(lhs: crate::Unity::Mathematics::double4x2, rhs: crate::Unity::Mathematics::double4x2) -> crate::Unity::Mathematics::double4x2 = "op_Division";
            static fn op_Division_double4x2_f64_1(lhs: crate::Unity::Mathematics::double4x2, rhs: f64) -> crate::Unity::Mathematics::double4x2 = "op_Division";
            static fn op_Division_f64_double4x2_2(lhs: f64, rhs: crate::Unity::Mathematics::double4x2) -> crate::Unity::Mathematics::double4x2 = "op_Division";
            static fn op_Equality_double4x2_double4x2_0(lhs: crate::Unity::Mathematics::double4x2, rhs: crate::Unity::Mathematics::double4x2) -> crate::Unity::Mathematics::bool4x2 = "op_Equality";
            static fn op_Equality_double4x2_f64_1(lhs: crate::Unity::Mathematics::double4x2, rhs: f64) -> crate::Unity::Mathematics::bool4x2 = "op_Equality";
            static fn op_Equality_f64_double4x2_2(lhs: f64, rhs: crate::Unity::Mathematics::double4x2) -> crate::Unity::Mathematics::bool4x2 = "op_Equality";
            static fn op_Explicit__cordl_bool0(v: bool) -> crate::Unity::Mathematics::double4x2 = "op_Explicit";
            static fn op_Explicit_bool4x2_1(v: crate::Unity::Mathematics::bool4x2) -> crate::Unity::Mathematics::double4x2 = "op_Explicit";
            static fn op_GreaterThanOrEqual_double4x2_double4x2_0(lhs: crate::Unity::Mathematics::double4x2, rhs: crate::Unity::Mathematics::double4x2) -> crate::Unity::Mathematics::bool4x2 = "op_GreaterThanOrEqual";
            static fn op_GreaterThanOrEqual_double4x2_f64_1(lhs: crate::Unity::Mathematics::double4x2, rhs: f64) -> crate::Unity::Mathematics::bool4x2 = "op_GreaterThanOrEqual";
            static fn op_GreaterThanOrEqual_f64_double4x2_2(lhs: f64, rhs: crate::Unity::Mathematics::double4x2) -> crate::Unity::Mathematics::bool4x2 = "op_GreaterThanOrEqual";
            static fn op_GreaterThan_double4x2_double4x2_0(lhs: crate::Unity::Mathematics::double4x2, rhs: crate::Unity::Mathematics::double4x2) -> crate::Unity::Mathematics::bool4x2 = "op_GreaterThan";
            static fn op_GreaterThan_double4x2_f64_1(lhs: crate::Unity::Mathematics::double4x2, rhs: f64) -> crate::Unity::Mathematics::bool4x2 = "op_GreaterThan";
            static fn op_GreaterThan_f64_double4x2_2(lhs: f64, rhs: crate::Unity::Mathematics::double4x2) -> crate::Unity::Mathematics::bool4x2 = "op_GreaterThan";
            static fn op_Implicit_f32_5(v: f32) -> crate::Unity::Mathematics::double4x2 = "op_Implicit";
            static fn op_Implicit_f64_0(v: f64) -> crate::Unity::Mathematics::double4x2 = "op_Implicit";
            static fn op_Implicit_float4x2_6(v: crate::Unity::Mathematics::float4x2) -> crate::Unity::Mathematics::double4x2 = "op_Implicit";
            static fn op_Implicit_i32_1(v: i32) -> crate::Unity::Mathematics::double4x2 = "op_Implicit";
            static fn op_Implicit_int4x2_2(v: crate::Unity::Mathematics::int4x2) -> crate::Unity::Mathematics::double4x2 = "op_Implicit";
            static fn op_Implicit_u32_3(v: u32) -> crate::Unity::Mathematics::double4x2 = "op_Implicit";
            static fn op_Implicit_uint4x2_4(v: crate::Unity::Mathematics::uint4x2) -> crate::Unity::Mathematics::double4x2 = "op_Implicit";
            static fn op_Increment(val: crate::Unity::Mathematics::double4x2) -> crate::Unity::Mathematics::double4x2;
            static fn op_Inequality_double4x2_double4x2_0(lhs: crate::Unity::Mathematics::double4x2, rhs: crate::Unity::Mathematics::double4x2) -> crate::Unity::Mathematics::bool4x2 = "op_Inequality";
            static fn op_Inequality_double4x2_f64_1(lhs: crate::Unity::Mathematics::double4x2, rhs: f64) -> crate::Unity::Mathematics::bool4x2 = "op_Inequality";
            static fn op_Inequality_f64_double4x2_2(lhs: f64, rhs: crate::Unity::Mathematics::double4x2) -> crate::Unity::Mathematics::bool4x2 = "op_Inequality";
            static fn op_LessThanOrEqual_double4x2_double4x2_0(lhs: crate::Unity::Mathematics::double4x2, rhs: crate::Unity::Mathematics::double4x2) -> crate::Unity::Mathematics::bool4x2 = "op_LessThanOrEqual";
            static fn op_LessThanOrEqual_double4x2_f64_1(lhs: crate::Unity::Mathematics::double4x2, rhs: f64) -> crate::Unity::Mathematics::bool4x2 = "op_LessThanOrEqual";
            static fn op_LessThanOrEqual_f64_double4x2_2(lhs: f64, rhs: crate::Unity::Mathematics::double4x2) -> crate::Unity::Mathematics::bool4x2 = "op_LessThanOrEqual";
            static fn op_LessThan_double4x2_double4x2_0(lhs: crate::Unity::Mathematics::double4x2, rhs: crate::Unity::Mathematics::double4x2) -> crate::Unity::Mathematics::bool4x2 = "op_LessThan";
            static fn op_LessThan_double4x2_f64_1(lhs: crate::Unity::Mathematics::double4x2, rhs: f64) -> crate::Unity::Mathematics::bool4x2 = "op_LessThan";
            static fn op_LessThan_f64_double4x2_2(lhs: f64, rhs: crate::Unity::Mathematics::double4x2) -> crate::Unity::Mathematics::bool4x2 = "op_LessThan";
            static fn op_Modulus_double4x2_double4x2_0(lhs: crate::Unity::Mathematics::double4x2, rhs: crate::Unity::Mathematics::double4x2) -> crate::Unity::Mathematics::double4x2 = "op_Modulus";
            static fn op_Modulus_double4x2_f64_1(lhs: crate::Unity::Mathematics::double4x2, rhs: f64) -> crate::Unity::Mathematics::double4x2 = "op_Modulus";
            static fn op_Modulus_f64_double4x2_2(lhs: f64, rhs: crate::Unity::Mathematics::double4x2) -> crate::Unity::Mathematics::double4x2 = "op_Modulus";
            static fn op_Multiply_double4x2_double4x2_0(lhs: crate::Unity::Mathematics::double4x2, rhs: crate::Unity::Mathematics::double4x2) -> crate::Unity::Mathematics::double4x2 = "op_Multiply";
            static fn op_Multiply_double4x2_f64_1(lhs: crate::Unity::Mathematics::double4x2, rhs: f64) -> crate::Unity::Mathematics::double4x2 = "op_Multiply";
            static fn op_Multiply_f64_double4x2_2(lhs: f64, rhs: crate::Unity::Mathematics::double4x2) -> crate::Unity::Mathematics::double4x2 = "op_Multiply";
            static fn op_Subtraction_double4x2_double4x2_0(lhs: crate::Unity::Mathematics::double4x2, rhs: crate::Unity::Mathematics::double4x2) -> crate::Unity::Mathematics::double4x2 = "op_Subtraction";
            static fn op_Subtraction_double4x2_f64_1(lhs: crate::Unity::Mathematics::double4x2, rhs: f64) -> crate::Unity::Mathematics::double4x2 = "op_Subtraction";
            static fn op_Subtraction_f64_double4x2_2(lhs: f64, rhs: crate::Unity::Mathematics::double4x2) -> crate::Unity::Mathematics::double4x2 = "op_Subtraction";
            static fn op_UnaryNegation(val: crate::Unity::Mathematics::double4x2) -> crate::Unity::Mathematics::double4x2;
            static fn op_UnaryPlus(val: crate::Unity::Mathematics::double4x2) -> crate::Unity::Mathematics::double4x2;
        }
    }
}

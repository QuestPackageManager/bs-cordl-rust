use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Mathematics+float2x2")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "float2x2", feature = "Unity+Mathematics+float2x2")]
    struct float2x2 {
        implements {
            crate::System::IEquatable_1<crate::Unity::Mathematics::float2x2>,
            crate::System::IFormattable,
        }
        fields {
            pub c0: crate::Unity::Mathematics::float2,
            pub c1: crate::Unity::Mathematics::float2,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(o: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_float2x2_0(rhs: crate::Unity::Mathematics::float2x2) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn Rotate(angle: f32) -> crate::Unity::Mathematics::float2x2;
            static fn Scale_f32_0(s: f32) -> crate::Unity::Mathematics::float2x2 = "Scale";
            static fn Scale_f32_f32_1(x: f32, y: f32) -> crate::Unity::Mathematics::float2x2 = "Scale";
            static fn Scale_float2_2(v: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::float2x2 = "Scale";
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider1(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor__cordl_bool3(v: bool) = ".ctor";
            inst fn _ctor_bool2x2_4(v: crate::Unity::Mathematics::bool2x2) = ".ctor";
            inst fn _ctor_double2x2_10(v: crate::Unity::Mathematics::double2x2) = ".ctor";
            inst fn _ctor_f32_2(v: f32) = ".ctor";
            inst fn _ctor_f32_f32_f32_f32_1(m00: f32, m01: f32, m10: f32, m11: f32) = ".ctor";
            inst fn _ctor_f64_9(v: f64) = ".ctor";
            inst fn _ctor_float2_float2_0(c0: crate::Unity::Mathematics::float2, c1: crate::Unity::Mathematics::float2) = ".ctor";
            inst fn _ctor_i32_5(v: i32) = ".ctor";
            inst fn _ctor_int2x2_6(v: crate::Unity::Mathematics::int2x2) = ".ctor";
            inst fn _ctor_u32_7(v: u32) = ".ctor";
            inst fn _ctor_uint2x2_8(v: crate::Unity::Mathematics::uint2x2) = ".ctor";
            inst fn get_Item(index: i32) -> crate::Unity::Mathematics::float2 as __il::ByRefMut<crate::Unity::Mathematics::float2>;
            static fn op_Addition_f32_float2x2_2(lhs: f32, rhs: crate::Unity::Mathematics::float2x2) -> crate::Unity::Mathematics::float2x2 = "op_Addition";
            static fn op_Addition_float2x2_f32_1(lhs: crate::Unity::Mathematics::float2x2, rhs: f32) -> crate::Unity::Mathematics::float2x2 = "op_Addition";
            static fn op_Addition_float2x2_float2x2_0(lhs: crate::Unity::Mathematics::float2x2, rhs: crate::Unity::Mathematics::float2x2) -> crate::Unity::Mathematics::float2x2 = "op_Addition";
            static fn op_Decrement(val: crate::Unity::Mathematics::float2x2) -> crate::Unity::Mathematics::float2x2;
            static fn op_Division_f32_float2x2_2(lhs: f32, rhs: crate::Unity::Mathematics::float2x2) -> crate::Unity::Mathematics::float2x2 = "op_Division";
            static fn op_Division_float2x2_f32_1(lhs: crate::Unity::Mathematics::float2x2, rhs: f32) -> crate::Unity::Mathematics::float2x2 = "op_Division";
            static fn op_Division_float2x2_float2x2_0(lhs: crate::Unity::Mathematics::float2x2, rhs: crate::Unity::Mathematics::float2x2) -> crate::Unity::Mathematics::float2x2 = "op_Division";
            static fn op_Equality_f32_float2x2_2(lhs: f32, rhs: crate::Unity::Mathematics::float2x2) -> crate::Unity::Mathematics::bool2x2 = "op_Equality";
            static fn op_Equality_float2x2_f32_1(lhs: crate::Unity::Mathematics::float2x2, rhs: f32) -> crate::Unity::Mathematics::bool2x2 = "op_Equality";
            static fn op_Equality_float2x2_float2x2_0(lhs: crate::Unity::Mathematics::float2x2, rhs: crate::Unity::Mathematics::float2x2) -> crate::Unity::Mathematics::bool2x2 = "op_Equality";
            static fn op_Explicit__cordl_bool0(v: bool) -> crate::Unity::Mathematics::float2x2 = "op_Explicit";
            static fn op_Explicit_bool2x2_1(v: crate::Unity::Mathematics::bool2x2) -> crate::Unity::Mathematics::float2x2 = "op_Explicit";
            static fn op_Explicit_double2x2_3(v: crate::Unity::Mathematics::double2x2) -> crate::Unity::Mathematics::float2x2 = "op_Explicit";
            static fn op_Explicit_f64_2(v: f64) -> crate::Unity::Mathematics::float2x2 = "op_Explicit";
            static fn op_GreaterThanOrEqual_f32_float2x2_2(lhs: f32, rhs: crate::Unity::Mathematics::float2x2) -> crate::Unity::Mathematics::bool2x2 = "op_GreaterThanOrEqual";
            static fn op_GreaterThanOrEqual_float2x2_f32_1(lhs: crate::Unity::Mathematics::float2x2, rhs: f32) -> crate::Unity::Mathematics::bool2x2 = "op_GreaterThanOrEqual";
            static fn op_GreaterThanOrEqual_float2x2_float2x2_0(lhs: crate::Unity::Mathematics::float2x2, rhs: crate::Unity::Mathematics::float2x2) -> crate::Unity::Mathematics::bool2x2 = "op_GreaterThanOrEqual";
            static fn op_GreaterThan_f32_float2x2_2(lhs: f32, rhs: crate::Unity::Mathematics::float2x2) -> crate::Unity::Mathematics::bool2x2 = "op_GreaterThan";
            static fn op_GreaterThan_float2x2_f32_1(lhs: crate::Unity::Mathematics::float2x2, rhs: f32) -> crate::Unity::Mathematics::bool2x2 = "op_GreaterThan";
            static fn op_GreaterThan_float2x2_float2x2_0(lhs: crate::Unity::Mathematics::float2x2, rhs: crate::Unity::Mathematics::float2x2) -> crate::Unity::Mathematics::bool2x2 = "op_GreaterThan";
            static fn op_Implicit_f32_0(v: f32) -> crate::Unity::Mathematics::float2x2 = "op_Implicit";
            static fn op_Implicit_i32_1(v: i32) -> crate::Unity::Mathematics::float2x2 = "op_Implicit";
            static fn op_Implicit_int2x2_2(v: crate::Unity::Mathematics::int2x2) -> crate::Unity::Mathematics::float2x2 = "op_Implicit";
            static fn op_Implicit_u32_3(v: u32) -> crate::Unity::Mathematics::float2x2 = "op_Implicit";
            static fn op_Implicit_uint2x2_4(v: crate::Unity::Mathematics::uint2x2) -> crate::Unity::Mathematics::float2x2 = "op_Implicit";
            static fn op_Increment(val: crate::Unity::Mathematics::float2x2) -> crate::Unity::Mathematics::float2x2;
            static fn op_Inequality_f32_float2x2_2(lhs: f32, rhs: crate::Unity::Mathematics::float2x2) -> crate::Unity::Mathematics::bool2x2 = "op_Inequality";
            static fn op_Inequality_float2x2_f32_1(lhs: crate::Unity::Mathematics::float2x2, rhs: f32) -> crate::Unity::Mathematics::bool2x2 = "op_Inequality";
            static fn op_Inequality_float2x2_float2x2_0(lhs: crate::Unity::Mathematics::float2x2, rhs: crate::Unity::Mathematics::float2x2) -> crate::Unity::Mathematics::bool2x2 = "op_Inequality";
            static fn op_LessThanOrEqual_f32_float2x2_2(lhs: f32, rhs: crate::Unity::Mathematics::float2x2) -> crate::Unity::Mathematics::bool2x2 = "op_LessThanOrEqual";
            static fn op_LessThanOrEqual_float2x2_f32_1(lhs: crate::Unity::Mathematics::float2x2, rhs: f32) -> crate::Unity::Mathematics::bool2x2 = "op_LessThanOrEqual";
            static fn op_LessThanOrEqual_float2x2_float2x2_0(lhs: crate::Unity::Mathematics::float2x2, rhs: crate::Unity::Mathematics::float2x2) -> crate::Unity::Mathematics::bool2x2 = "op_LessThanOrEqual";
            static fn op_LessThan_f32_float2x2_2(lhs: f32, rhs: crate::Unity::Mathematics::float2x2) -> crate::Unity::Mathematics::bool2x2 = "op_LessThan";
            static fn op_LessThan_float2x2_f32_1(lhs: crate::Unity::Mathematics::float2x2, rhs: f32) -> crate::Unity::Mathematics::bool2x2 = "op_LessThan";
            static fn op_LessThan_float2x2_float2x2_0(lhs: crate::Unity::Mathematics::float2x2, rhs: crate::Unity::Mathematics::float2x2) -> crate::Unity::Mathematics::bool2x2 = "op_LessThan";
            static fn op_Modulus_f32_float2x2_2(lhs: f32, rhs: crate::Unity::Mathematics::float2x2) -> crate::Unity::Mathematics::float2x2 = "op_Modulus";
            static fn op_Modulus_float2x2_f32_1(lhs: crate::Unity::Mathematics::float2x2, rhs: f32) -> crate::Unity::Mathematics::float2x2 = "op_Modulus";
            static fn op_Modulus_float2x2_float2x2_0(lhs: crate::Unity::Mathematics::float2x2, rhs: crate::Unity::Mathematics::float2x2) -> crate::Unity::Mathematics::float2x2 = "op_Modulus";
            static fn op_Multiply_f32_float2x2_2(lhs: f32, rhs: crate::Unity::Mathematics::float2x2) -> crate::Unity::Mathematics::float2x2 = "op_Multiply";
            static fn op_Multiply_float2x2_f32_1(lhs: crate::Unity::Mathematics::float2x2, rhs: f32) -> crate::Unity::Mathematics::float2x2 = "op_Multiply";
            static fn op_Multiply_float2x2_float2x2_0(lhs: crate::Unity::Mathematics::float2x2, rhs: crate::Unity::Mathematics::float2x2) -> crate::Unity::Mathematics::float2x2 = "op_Multiply";
            static fn op_Subtraction_f32_float2x2_2(lhs: f32, rhs: crate::Unity::Mathematics::float2x2) -> crate::Unity::Mathematics::float2x2 = "op_Subtraction";
            static fn op_Subtraction_float2x2_f32_1(lhs: crate::Unity::Mathematics::float2x2, rhs: f32) -> crate::Unity::Mathematics::float2x2 = "op_Subtraction";
            static fn op_Subtraction_float2x2_float2x2_0(lhs: crate::Unity::Mathematics::float2x2, rhs: crate::Unity::Mathematics::float2x2) -> crate::Unity::Mathematics::float2x2 = "op_Subtraction";
            static fn op_UnaryNegation(val: crate::Unity::Mathematics::float2x2) -> crate::Unity::Mathematics::float2x2;
            static fn op_UnaryPlus(val: crate::Unity::Mathematics::float2x2) -> crate::Unity::Mathematics::float2x2;
        }
    }
}

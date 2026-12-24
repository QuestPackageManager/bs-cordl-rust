use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Mathematics+float4x3")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "float4x3", feature = "Unity+Mathematics+float4x3")]
    struct float4x3 {
        implements {
            crate::System::IEquatable_1<crate::Unity::Mathematics::float4x3>,
            crate::System::IFormattable,
        }
        fields {
            pub c0: crate::Unity::Mathematics::float4,
            pub c1: crate::Unity::Mathematics::float4,
            pub c2: crate::Unity::Mathematics::float4,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(o: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_float4x3_0(rhs: crate::Unity::Mathematics::float4x3) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider1(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor__cordl_bool3(v: bool) = ".ctor";
            inst fn _ctor_bool4x3_4(v: crate::Unity::Mathematics::bool4x3) = ".ctor";
            inst fn _ctor_double4x3_10(v: crate::Unity::Mathematics::double4x3) = ".ctor";
            inst fn _ctor_f32_2(v: f32) = ".ctor";
            inst fn _ctor_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_f32_1(m00: f32, m01: f32, m02: f32, m10: f32, m11: f32, m12: f32, m20: f32, m21: f32, m22: f32, m30: f32, m31: f32, m32: f32) = ".ctor";
            inst fn _ctor_f64_9(v: f64) = ".ctor";
            inst fn _ctor_float4_float4_float4_0(c0: crate::Unity::Mathematics::float4, c1: crate::Unity::Mathematics::float4, c2: crate::Unity::Mathematics::float4) = ".ctor";
            inst fn _ctor_i32_5(v: i32) = ".ctor";
            inst fn _ctor_int4x3_6(v: crate::Unity::Mathematics::int4x3) = ".ctor";
            inst fn _ctor_u32_7(v: u32) = ".ctor";
            inst fn _ctor_uint4x3_8(v: crate::Unity::Mathematics::uint4x3) = ".ctor";
            inst fn get_Item(index: i32) -> crate::Unity::Mathematics::float4 as __il::ByRefMut<crate::Unity::Mathematics::float4>;
            static fn op_Addition_f32_float4x3_2(lhs: f32, rhs: crate::Unity::Mathematics::float4x3) -> crate::Unity::Mathematics::float4x3 = "op_Addition";
            static fn op_Addition_float4x3_f32_1(lhs: crate::Unity::Mathematics::float4x3, rhs: f32) -> crate::Unity::Mathematics::float4x3 = "op_Addition";
            static fn op_Addition_float4x3_float4x3_0(lhs: crate::Unity::Mathematics::float4x3, rhs: crate::Unity::Mathematics::float4x3) -> crate::Unity::Mathematics::float4x3 = "op_Addition";
            static fn op_Decrement(val: crate::Unity::Mathematics::float4x3) -> crate::Unity::Mathematics::float4x3;
            static fn op_Division_f32_float4x3_2(lhs: f32, rhs: crate::Unity::Mathematics::float4x3) -> crate::Unity::Mathematics::float4x3 = "op_Division";
            static fn op_Division_float4x3_f32_1(lhs: crate::Unity::Mathematics::float4x3, rhs: f32) -> crate::Unity::Mathematics::float4x3 = "op_Division";
            static fn op_Division_float4x3_float4x3_0(lhs: crate::Unity::Mathematics::float4x3, rhs: crate::Unity::Mathematics::float4x3) -> crate::Unity::Mathematics::float4x3 = "op_Division";
            static fn op_Equality_f32_float4x3_2(lhs: f32, rhs: crate::Unity::Mathematics::float4x3) -> crate::Unity::Mathematics::bool4x3 = "op_Equality";
            static fn op_Equality_float4x3_f32_1(lhs: crate::Unity::Mathematics::float4x3, rhs: f32) -> crate::Unity::Mathematics::bool4x3 = "op_Equality";
            static fn op_Equality_float4x3_float4x3_0(lhs: crate::Unity::Mathematics::float4x3, rhs: crate::Unity::Mathematics::float4x3) -> crate::Unity::Mathematics::bool4x3 = "op_Equality";
            static fn op_Explicit__cordl_bool0(v: bool) -> crate::Unity::Mathematics::float4x3 = "op_Explicit";
            static fn op_Explicit_bool4x3_1(v: crate::Unity::Mathematics::bool4x3) -> crate::Unity::Mathematics::float4x3 = "op_Explicit";
            static fn op_Explicit_double4x3_3(v: crate::Unity::Mathematics::double4x3) -> crate::Unity::Mathematics::float4x3 = "op_Explicit";
            static fn op_Explicit_f64_2(v: f64) -> crate::Unity::Mathematics::float4x3 = "op_Explicit";
            static fn op_GreaterThanOrEqual_f32_float4x3_2(lhs: f32, rhs: crate::Unity::Mathematics::float4x3) -> crate::Unity::Mathematics::bool4x3 = "op_GreaterThanOrEqual";
            static fn op_GreaterThanOrEqual_float4x3_f32_1(lhs: crate::Unity::Mathematics::float4x3, rhs: f32) -> crate::Unity::Mathematics::bool4x3 = "op_GreaterThanOrEqual";
            static fn op_GreaterThanOrEqual_float4x3_float4x3_0(lhs: crate::Unity::Mathematics::float4x3, rhs: crate::Unity::Mathematics::float4x3) -> crate::Unity::Mathematics::bool4x3 = "op_GreaterThanOrEqual";
            static fn op_GreaterThan_f32_float4x3_2(lhs: f32, rhs: crate::Unity::Mathematics::float4x3) -> crate::Unity::Mathematics::bool4x3 = "op_GreaterThan";
            static fn op_GreaterThan_float4x3_f32_1(lhs: crate::Unity::Mathematics::float4x3, rhs: f32) -> crate::Unity::Mathematics::bool4x3 = "op_GreaterThan";
            static fn op_GreaterThan_float4x3_float4x3_0(lhs: crate::Unity::Mathematics::float4x3, rhs: crate::Unity::Mathematics::float4x3) -> crate::Unity::Mathematics::bool4x3 = "op_GreaterThan";
            static fn op_Implicit_f32_0(v: f32) -> crate::Unity::Mathematics::float4x3 = "op_Implicit";
            static fn op_Implicit_i32_1(v: i32) -> crate::Unity::Mathematics::float4x3 = "op_Implicit";
            static fn op_Implicit_int4x3_2(v: crate::Unity::Mathematics::int4x3) -> crate::Unity::Mathematics::float4x3 = "op_Implicit";
            static fn op_Implicit_u32_3(v: u32) -> crate::Unity::Mathematics::float4x3 = "op_Implicit";
            static fn op_Implicit_uint4x3_4(v: crate::Unity::Mathematics::uint4x3) -> crate::Unity::Mathematics::float4x3 = "op_Implicit";
            static fn op_Increment(val: crate::Unity::Mathematics::float4x3) -> crate::Unity::Mathematics::float4x3;
            static fn op_Inequality_f32_float4x3_2(lhs: f32, rhs: crate::Unity::Mathematics::float4x3) -> crate::Unity::Mathematics::bool4x3 = "op_Inequality";
            static fn op_Inequality_float4x3_f32_1(lhs: crate::Unity::Mathematics::float4x3, rhs: f32) -> crate::Unity::Mathematics::bool4x3 = "op_Inequality";
            static fn op_Inequality_float4x3_float4x3_0(lhs: crate::Unity::Mathematics::float4x3, rhs: crate::Unity::Mathematics::float4x3) -> crate::Unity::Mathematics::bool4x3 = "op_Inequality";
            static fn op_LessThanOrEqual_f32_float4x3_2(lhs: f32, rhs: crate::Unity::Mathematics::float4x3) -> crate::Unity::Mathematics::bool4x3 = "op_LessThanOrEqual";
            static fn op_LessThanOrEqual_float4x3_f32_1(lhs: crate::Unity::Mathematics::float4x3, rhs: f32) -> crate::Unity::Mathematics::bool4x3 = "op_LessThanOrEqual";
            static fn op_LessThanOrEqual_float4x3_float4x3_0(lhs: crate::Unity::Mathematics::float4x3, rhs: crate::Unity::Mathematics::float4x3) -> crate::Unity::Mathematics::bool4x3 = "op_LessThanOrEqual";
            static fn op_LessThan_f32_float4x3_2(lhs: f32, rhs: crate::Unity::Mathematics::float4x3) -> crate::Unity::Mathematics::bool4x3 = "op_LessThan";
            static fn op_LessThan_float4x3_f32_1(lhs: crate::Unity::Mathematics::float4x3, rhs: f32) -> crate::Unity::Mathematics::bool4x3 = "op_LessThan";
            static fn op_LessThan_float4x3_float4x3_0(lhs: crate::Unity::Mathematics::float4x3, rhs: crate::Unity::Mathematics::float4x3) -> crate::Unity::Mathematics::bool4x3 = "op_LessThan";
            static fn op_Modulus_f32_float4x3_2(lhs: f32, rhs: crate::Unity::Mathematics::float4x3) -> crate::Unity::Mathematics::float4x3 = "op_Modulus";
            static fn op_Modulus_float4x3_f32_1(lhs: crate::Unity::Mathematics::float4x3, rhs: f32) -> crate::Unity::Mathematics::float4x3 = "op_Modulus";
            static fn op_Modulus_float4x3_float4x3_0(lhs: crate::Unity::Mathematics::float4x3, rhs: crate::Unity::Mathematics::float4x3) -> crate::Unity::Mathematics::float4x3 = "op_Modulus";
            static fn op_Multiply_f32_float4x3_2(lhs: f32, rhs: crate::Unity::Mathematics::float4x3) -> crate::Unity::Mathematics::float4x3 = "op_Multiply";
            static fn op_Multiply_float4x3_f32_1(lhs: crate::Unity::Mathematics::float4x3, rhs: f32) -> crate::Unity::Mathematics::float4x3 = "op_Multiply";
            static fn op_Multiply_float4x3_float4x3_0(lhs: crate::Unity::Mathematics::float4x3, rhs: crate::Unity::Mathematics::float4x3) -> crate::Unity::Mathematics::float4x3 = "op_Multiply";
            static fn op_Subtraction_f32_float4x3_2(lhs: f32, rhs: crate::Unity::Mathematics::float4x3) -> crate::Unity::Mathematics::float4x3 = "op_Subtraction";
            static fn op_Subtraction_float4x3_f32_1(lhs: crate::Unity::Mathematics::float4x3, rhs: f32) -> crate::Unity::Mathematics::float4x3 = "op_Subtraction";
            static fn op_Subtraction_float4x3_float4x3_0(lhs: crate::Unity::Mathematics::float4x3, rhs: crate::Unity::Mathematics::float4x3) -> crate::Unity::Mathematics::float4x3 = "op_Subtraction";
            static fn op_UnaryNegation(val: crate::Unity::Mathematics::float4x3) -> crate::Unity::Mathematics::float4x3;
            static fn op_UnaryPlus(val: crate::Unity::Mathematics::float4x3) -> crate::Unity::Mathematics::float4x3;
        }
    }
}

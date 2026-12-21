use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Mathematics+uint2")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "uint2", feature = "Unity+Mathematics+uint2")]
    struct uint2 {
        implements {
            crate::System::IEquatable_1<crate::Unity::Mathematics::uint2>,
            crate::System::IFormattable,
        }
        fields {
            pub x: u32,
            pub y: u32,
        }
        types {
            #[cfg(feature = "Unity+Mathematics+uint2+DebuggerProxy")]
            pub DebuggerProxy = crate::Unity::Mathematics::uint2_DebuggerProxy;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(o: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_uint2_0(rhs: crate::Unity::Mathematics::uint2) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider1(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor__cordl_bool3(v: bool) = ".ctor";
            inst fn _ctor_bool2_4(v: crate::Unity::Mathematics::bool2) = ".ctor";
            inst fn _ctor_double2_10(v: crate::Unity::Mathematics::double2) = ".ctor";
            inst fn _ctor_f32_7(v: f32) = ".ctor";
            inst fn _ctor_f64_9(v: f64) = ".ctor";
            inst fn _ctor_float2_8(v: crate::Unity::Mathematics::float2) = ".ctor";
            inst fn _ctor_i32_5(v: i32) = ".ctor";
            inst fn _ctor_int2_6(v: crate::Unity::Mathematics::int2) = ".ctor";
            inst fn _ctor_u32_2(v: u32) = ".ctor";
            inst fn _ctor_u32_u32_0(x: u32, y: u32) = ".ctor";
            inst fn _ctor_uint2_1(xy: crate::Unity::Mathematics::uint2) = ".ctor";
            inst fn get_Item(index: i32) -> u32;
            inst fn get_xx() -> crate::Unity::Mathematics::uint2;
            inst fn get_xxx() -> crate::Unity::Mathematics::uint3;
            inst fn get_xxxx() -> crate::Unity::Mathematics::uint4;
            inst fn get_xxxy() -> crate::Unity::Mathematics::uint4;
            inst fn get_xxy() -> crate::Unity::Mathematics::uint3;
            inst fn get_xxyx() -> crate::Unity::Mathematics::uint4;
            inst fn get_xxyy() -> crate::Unity::Mathematics::uint4;
            inst fn get_xy() -> crate::Unity::Mathematics::uint2;
            inst fn get_xyx() -> crate::Unity::Mathematics::uint3;
            inst fn get_xyxx() -> crate::Unity::Mathematics::uint4;
            inst fn get_xyxy() -> crate::Unity::Mathematics::uint4;
            inst fn get_xyy() -> crate::Unity::Mathematics::uint3;
            inst fn get_xyyx() -> crate::Unity::Mathematics::uint4;
            inst fn get_xyyy() -> crate::Unity::Mathematics::uint4;
            inst fn get_yx() -> crate::Unity::Mathematics::uint2;
            inst fn get_yxx() -> crate::Unity::Mathematics::uint3;
            inst fn get_yxxx() -> crate::Unity::Mathematics::uint4;
            inst fn get_yxxy() -> crate::Unity::Mathematics::uint4;
            inst fn get_yxy() -> crate::Unity::Mathematics::uint3;
            inst fn get_yxyx() -> crate::Unity::Mathematics::uint4;
            inst fn get_yxyy() -> crate::Unity::Mathematics::uint4;
            inst fn get_yy() -> crate::Unity::Mathematics::uint2;
            inst fn get_yyx() -> crate::Unity::Mathematics::uint3;
            inst fn get_yyxx() -> crate::Unity::Mathematics::uint4;
            inst fn get_yyxy() -> crate::Unity::Mathematics::uint4;
            inst fn get_yyy() -> crate::Unity::Mathematics::uint3;
            inst fn get_yyyx() -> crate::Unity::Mathematics::uint4;
            inst fn get_yyyy() -> crate::Unity::Mathematics::uint4;
            static fn op_Addition_u32_uint2_2(lhs: u32, rhs: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::uint2 = "op_Addition";
            static fn op_Addition_uint2_u32_1(lhs: crate::Unity::Mathematics::uint2, rhs: u32) -> crate::Unity::Mathematics::uint2 = "op_Addition";
            static fn op_Addition_uint2_uint2_0(lhs: crate::Unity::Mathematics::uint2, rhs: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::uint2 = "op_Addition";
            static fn op_BitwiseAnd_u32_uint2_2(lhs: u32, rhs: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::uint2 = "op_BitwiseAnd";
            static fn op_BitwiseAnd_uint2_u32_1(lhs: crate::Unity::Mathematics::uint2, rhs: u32) -> crate::Unity::Mathematics::uint2 = "op_BitwiseAnd";
            static fn op_BitwiseAnd_uint2_uint2_0(lhs: crate::Unity::Mathematics::uint2, rhs: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::uint2 = "op_BitwiseAnd";
            static fn op_BitwiseOr_u32_uint2_2(lhs: u32, rhs: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::uint2 = "op_BitwiseOr";
            static fn op_BitwiseOr_uint2_u32_1(lhs: crate::Unity::Mathematics::uint2, rhs: u32) -> crate::Unity::Mathematics::uint2 = "op_BitwiseOr";
            static fn op_BitwiseOr_uint2_uint2_0(lhs: crate::Unity::Mathematics::uint2, rhs: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::uint2 = "op_BitwiseOr";
            static fn op_Decrement(val: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::uint2;
            static fn op_Division_u32_uint2_2(lhs: u32, rhs: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::uint2 = "op_Division";
            static fn op_Division_uint2_u32_1(lhs: crate::Unity::Mathematics::uint2, rhs: u32) -> crate::Unity::Mathematics::uint2 = "op_Division";
            static fn op_Division_uint2_uint2_0(lhs: crate::Unity::Mathematics::uint2, rhs: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::uint2 = "op_Division";
            static fn op_Equality_u32_uint2_2(lhs: u32, rhs: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::bool2 = "op_Equality";
            static fn op_Equality_uint2_u32_1(lhs: crate::Unity::Mathematics::uint2, rhs: u32) -> crate::Unity::Mathematics::bool2 = "op_Equality";
            static fn op_Equality_uint2_uint2_0(lhs: crate::Unity::Mathematics::uint2, rhs: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::bool2 = "op_Equality";
            static fn op_ExclusiveOr_u32_uint2_2(lhs: u32, rhs: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::uint2 = "op_ExclusiveOr";
            static fn op_ExclusiveOr_uint2_u32_1(lhs: crate::Unity::Mathematics::uint2, rhs: u32) -> crate::Unity::Mathematics::uint2 = "op_ExclusiveOr";
            static fn op_ExclusiveOr_uint2_uint2_0(lhs: crate::Unity::Mathematics::uint2, rhs: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::uint2 = "op_ExclusiveOr";
            static fn op_Explicit__cordl_bool0(v: bool) -> crate::Unity::Mathematics::uint2 = "op_Explicit";
            static fn op_Explicit_bool2_1(v: crate::Unity::Mathematics::bool2) -> crate::Unity::Mathematics::uint2 = "op_Explicit";
            static fn op_Explicit_double2_7(v: crate::Unity::Mathematics::double2) -> crate::Unity::Mathematics::uint2 = "op_Explicit";
            static fn op_Explicit_f32_4(v: f32) -> crate::Unity::Mathematics::uint2 = "op_Explicit";
            static fn op_Explicit_f64_6(v: f64) -> crate::Unity::Mathematics::uint2 = "op_Explicit";
            static fn op_Explicit_float2_5(v: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::uint2 = "op_Explicit";
            static fn op_Explicit_i32_2(v: i32) -> crate::Unity::Mathematics::uint2 = "op_Explicit";
            static fn op_Explicit_int2_3(v: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::uint2 = "op_Explicit";
            static fn op_GreaterThanOrEqual_u32_uint2_2(lhs: u32, rhs: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::bool2 = "op_GreaterThanOrEqual";
            static fn op_GreaterThanOrEqual_uint2_u32_1(lhs: crate::Unity::Mathematics::uint2, rhs: u32) -> crate::Unity::Mathematics::bool2 = "op_GreaterThanOrEqual";
            static fn op_GreaterThanOrEqual_uint2_uint2_0(lhs: crate::Unity::Mathematics::uint2, rhs: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::bool2 = "op_GreaterThanOrEqual";
            static fn op_GreaterThan_u32_uint2_2(lhs: u32, rhs: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::bool2 = "op_GreaterThan";
            static fn op_GreaterThan_uint2_u32_1(lhs: crate::Unity::Mathematics::uint2, rhs: u32) -> crate::Unity::Mathematics::bool2 = "op_GreaterThan";
            static fn op_GreaterThan_uint2_uint2_0(lhs: crate::Unity::Mathematics::uint2, rhs: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::bool2 = "op_GreaterThan";
            static fn op_Implicit(v: u32) -> crate::Unity::Mathematics::uint2;
            static fn op_Increment(val: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::uint2;
            static fn op_Inequality_u32_uint2_2(lhs: u32, rhs: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::bool2 = "op_Inequality";
            static fn op_Inequality_uint2_u32_1(lhs: crate::Unity::Mathematics::uint2, rhs: u32) -> crate::Unity::Mathematics::bool2 = "op_Inequality";
            static fn op_Inequality_uint2_uint2_0(lhs: crate::Unity::Mathematics::uint2, rhs: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::bool2 = "op_Inequality";
            static fn op_LeftShift(x: crate::Unity::Mathematics::uint2, n: i32) -> crate::Unity::Mathematics::uint2;
            static fn op_LessThanOrEqual_u32_uint2_2(lhs: u32, rhs: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::bool2 = "op_LessThanOrEqual";
            static fn op_LessThanOrEqual_uint2_u32_1(lhs: crate::Unity::Mathematics::uint2, rhs: u32) -> crate::Unity::Mathematics::bool2 = "op_LessThanOrEqual";
            static fn op_LessThanOrEqual_uint2_uint2_0(lhs: crate::Unity::Mathematics::uint2, rhs: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::bool2 = "op_LessThanOrEqual";
            static fn op_LessThan_u32_uint2_2(lhs: u32, rhs: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::bool2 = "op_LessThan";
            static fn op_LessThan_uint2_u32_1(lhs: crate::Unity::Mathematics::uint2, rhs: u32) -> crate::Unity::Mathematics::bool2 = "op_LessThan";
            static fn op_LessThan_uint2_uint2_0(lhs: crate::Unity::Mathematics::uint2, rhs: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::bool2 = "op_LessThan";
            static fn op_Modulus_u32_uint2_2(lhs: u32, rhs: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::uint2 = "op_Modulus";
            static fn op_Modulus_uint2_u32_1(lhs: crate::Unity::Mathematics::uint2, rhs: u32) -> crate::Unity::Mathematics::uint2 = "op_Modulus";
            static fn op_Modulus_uint2_uint2_0(lhs: crate::Unity::Mathematics::uint2, rhs: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::uint2 = "op_Modulus";
            static fn op_Multiply_u32_uint2_2(lhs: u32, rhs: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::uint2 = "op_Multiply";
            static fn op_Multiply_uint2_u32_1(lhs: crate::Unity::Mathematics::uint2, rhs: u32) -> crate::Unity::Mathematics::uint2 = "op_Multiply";
            static fn op_Multiply_uint2_uint2_0(lhs: crate::Unity::Mathematics::uint2, rhs: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::uint2 = "op_Multiply";
            static fn op_OnesComplement(val: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::uint2;
            static fn op_RightShift(x: crate::Unity::Mathematics::uint2, n: i32) -> crate::Unity::Mathematics::uint2;
            static fn op_Subtraction_u32_uint2_2(lhs: u32, rhs: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::uint2 = "op_Subtraction";
            static fn op_Subtraction_uint2_u32_1(lhs: crate::Unity::Mathematics::uint2, rhs: u32) -> crate::Unity::Mathematics::uint2 = "op_Subtraction";
            static fn op_Subtraction_uint2_uint2_0(lhs: crate::Unity::Mathematics::uint2, rhs: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::uint2 = "op_Subtraction";
            static fn op_UnaryNegation(val: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::uint2;
            static fn op_UnaryPlus(val: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::uint2;
            inst fn set_Item(index: i32, value: u32);
            inst fn set_xy(value: crate::Unity::Mathematics::uint2);
            inst fn set_yx(value: crate::Unity::Mathematics::uint2);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Mathematics+uint2+DebuggerProxy")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "uint2/DebuggerProxy", feature = "Unity+Mathematics+uint2+DebuggerProxy")]
    class uint2_DebuggerProxy: __il::Il2CppObject {
        fields {
            pub x: u32,
            pub y: u32,
        }
        methods {
            ctor fn New(v: crate::Unity::Mathematics::uint2);
            inst fn _ctor(v: crate::Unity::Mathematics::uint2) = ".ctor";
        }
    }
}

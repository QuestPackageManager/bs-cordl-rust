use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Mathematics+int2")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "int2", feature = "Unity+Mathematics+int2")]
    struct int2 {
        implements {
            crate::System::IEquatable_1<crate::Unity::Mathematics::int2>,
            crate::System::IFormattable,
        }
        fields {
            pub x: i32,
            pub y: i32,
        }
        types {
            #[cfg(feature = "Unity+Mathematics+int2+DebuggerProxy")]
            pub DebuggerProxy = crate::Unity::Mathematics::int2_DebuggerProxy;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(o: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_int2_0(rhs: crate::Unity::Mathematics::int2) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider1(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor__cordl_bool3(v: bool) = ".ctor";
            inst fn _ctor_bool2_4(v: crate::Unity::Mathematics::bool2) = ".ctor";
            inst fn _ctor_double2_10(v: crate::Unity::Mathematics::double2) = ".ctor";
            inst fn _ctor_f32_7(v: f32) = ".ctor";
            inst fn _ctor_f64_9(v: f64) = ".ctor";
            inst fn _ctor_float2_8(v: crate::Unity::Mathematics::float2) = ".ctor";
            inst fn _ctor_i32_2(v: i32) = ".ctor";
            inst fn _ctor_i32_i32_0(x: i32, y: i32) = ".ctor";
            inst fn _ctor_int2_1(xy: crate::Unity::Mathematics::int2) = ".ctor";
            inst fn _ctor_u32_5(v: u32) = ".ctor";
            inst fn _ctor_uint2_6(v: crate::Unity::Mathematics::uint2) = ".ctor";
            inst fn get_Item(index: i32) -> i32;
            inst fn get_xx() -> crate::Unity::Mathematics::int2;
            inst fn get_xxx() -> crate::Unity::Mathematics::int3;
            inst fn get_xxxx() -> crate::Unity::Mathematics::int4;
            inst fn get_xxxy() -> crate::Unity::Mathematics::int4;
            inst fn get_xxy() -> crate::Unity::Mathematics::int3;
            inst fn get_xxyx() -> crate::Unity::Mathematics::int4;
            inst fn get_xxyy() -> crate::Unity::Mathematics::int4;
            inst fn get_xy() -> crate::Unity::Mathematics::int2;
            inst fn get_xyx() -> crate::Unity::Mathematics::int3;
            inst fn get_xyxx() -> crate::Unity::Mathematics::int4;
            inst fn get_xyxy() -> crate::Unity::Mathematics::int4;
            inst fn get_xyy() -> crate::Unity::Mathematics::int3;
            inst fn get_xyyx() -> crate::Unity::Mathematics::int4;
            inst fn get_xyyy() -> crate::Unity::Mathematics::int4;
            inst fn get_yx() -> crate::Unity::Mathematics::int2;
            inst fn get_yxx() -> crate::Unity::Mathematics::int3;
            inst fn get_yxxx() -> crate::Unity::Mathematics::int4;
            inst fn get_yxxy() -> crate::Unity::Mathematics::int4;
            inst fn get_yxy() -> crate::Unity::Mathematics::int3;
            inst fn get_yxyx() -> crate::Unity::Mathematics::int4;
            inst fn get_yxyy() -> crate::Unity::Mathematics::int4;
            inst fn get_yy() -> crate::Unity::Mathematics::int2;
            inst fn get_yyx() -> crate::Unity::Mathematics::int3;
            inst fn get_yyxx() -> crate::Unity::Mathematics::int4;
            inst fn get_yyxy() -> crate::Unity::Mathematics::int4;
            inst fn get_yyy() -> crate::Unity::Mathematics::int3;
            inst fn get_yyyx() -> crate::Unity::Mathematics::int4;
            inst fn get_yyyy() -> crate::Unity::Mathematics::int4;
            static fn op_Addition_i32_int2_2(lhs: i32, rhs: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::int2 = "op_Addition";
            static fn op_Addition_int2_i32_1(lhs: crate::Unity::Mathematics::int2, rhs: i32) -> crate::Unity::Mathematics::int2 = "op_Addition";
            static fn op_Addition_int2_int2_0(lhs: crate::Unity::Mathematics::int2, rhs: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::int2 = "op_Addition";
            static fn op_BitwiseAnd_i32_int2_2(lhs: i32, rhs: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::int2 = "op_BitwiseAnd";
            static fn op_BitwiseAnd_int2_i32_1(lhs: crate::Unity::Mathematics::int2, rhs: i32) -> crate::Unity::Mathematics::int2 = "op_BitwiseAnd";
            static fn op_BitwiseAnd_int2_int2_0(lhs: crate::Unity::Mathematics::int2, rhs: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::int2 = "op_BitwiseAnd";
            static fn op_BitwiseOr_i32_int2_2(lhs: i32, rhs: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::int2 = "op_BitwiseOr";
            static fn op_BitwiseOr_int2_i32_1(lhs: crate::Unity::Mathematics::int2, rhs: i32) -> crate::Unity::Mathematics::int2 = "op_BitwiseOr";
            static fn op_BitwiseOr_int2_int2_0(lhs: crate::Unity::Mathematics::int2, rhs: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::int2 = "op_BitwiseOr";
            static fn op_Decrement(val: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::int2;
            static fn op_Division_i32_int2_2(lhs: i32, rhs: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::int2 = "op_Division";
            static fn op_Division_int2_i32_1(lhs: crate::Unity::Mathematics::int2, rhs: i32) -> crate::Unity::Mathematics::int2 = "op_Division";
            static fn op_Division_int2_int2_0(lhs: crate::Unity::Mathematics::int2, rhs: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::int2 = "op_Division";
            static fn op_Equality_i32_int2_2(lhs: i32, rhs: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::bool2 = "op_Equality";
            static fn op_Equality_int2_i32_1(lhs: crate::Unity::Mathematics::int2, rhs: i32) -> crate::Unity::Mathematics::bool2 = "op_Equality";
            static fn op_Equality_int2_int2_0(lhs: crate::Unity::Mathematics::int2, rhs: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::bool2 = "op_Equality";
            static fn op_ExclusiveOr_i32_int2_2(lhs: i32, rhs: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::int2 = "op_ExclusiveOr";
            static fn op_ExclusiveOr_int2_i32_1(lhs: crate::Unity::Mathematics::int2, rhs: i32) -> crate::Unity::Mathematics::int2 = "op_ExclusiveOr";
            static fn op_ExclusiveOr_int2_int2_0(lhs: crate::Unity::Mathematics::int2, rhs: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::int2 = "op_ExclusiveOr";
            static fn op_Explicit__cordl_bool0(v: bool) -> crate::Unity::Mathematics::int2 = "op_Explicit";
            static fn op_Explicit_bool2_1(v: crate::Unity::Mathematics::bool2) -> crate::Unity::Mathematics::int2 = "op_Explicit";
            static fn op_Explicit_double2_7(v: crate::Unity::Mathematics::double2) -> crate::Unity::Mathematics::int2 = "op_Explicit";
            static fn op_Explicit_f32_4(v: f32) -> crate::Unity::Mathematics::int2 = "op_Explicit";
            static fn op_Explicit_f64_6(v: f64) -> crate::Unity::Mathematics::int2 = "op_Explicit";
            static fn op_Explicit_float2_5(v: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::int2 = "op_Explicit";
            static fn op_Explicit_u32_2(v: u32) -> crate::Unity::Mathematics::int2 = "op_Explicit";
            static fn op_Explicit_uint2_3(v: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::int2 = "op_Explicit";
            static fn op_GreaterThanOrEqual_i32_int2_2(lhs: i32, rhs: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::bool2 = "op_GreaterThanOrEqual";
            static fn op_GreaterThanOrEqual_int2_i32_1(lhs: crate::Unity::Mathematics::int2, rhs: i32) -> crate::Unity::Mathematics::bool2 = "op_GreaterThanOrEqual";
            static fn op_GreaterThanOrEqual_int2_int2_0(lhs: crate::Unity::Mathematics::int2, rhs: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::bool2 = "op_GreaterThanOrEqual";
            static fn op_GreaterThan_i32_int2_2(lhs: i32, rhs: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::bool2 = "op_GreaterThan";
            static fn op_GreaterThan_int2_i32_1(lhs: crate::Unity::Mathematics::int2, rhs: i32) -> crate::Unity::Mathematics::bool2 = "op_GreaterThan";
            static fn op_GreaterThan_int2_int2_0(lhs: crate::Unity::Mathematics::int2, rhs: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::bool2 = "op_GreaterThan";
            static fn op_Implicit(v: i32) -> crate::Unity::Mathematics::int2;
            static fn op_Increment(val: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::int2;
            static fn op_Inequality_i32_int2_2(lhs: i32, rhs: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::bool2 = "op_Inequality";
            static fn op_Inequality_int2_i32_1(lhs: crate::Unity::Mathematics::int2, rhs: i32) -> crate::Unity::Mathematics::bool2 = "op_Inequality";
            static fn op_Inequality_int2_int2_0(lhs: crate::Unity::Mathematics::int2, rhs: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::bool2 = "op_Inequality";
            static fn op_LeftShift(x: crate::Unity::Mathematics::int2, n: i32) -> crate::Unity::Mathematics::int2;
            static fn op_LessThanOrEqual_i32_int2_2(lhs: i32, rhs: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::bool2 = "op_LessThanOrEqual";
            static fn op_LessThanOrEqual_int2_i32_1(lhs: crate::Unity::Mathematics::int2, rhs: i32) -> crate::Unity::Mathematics::bool2 = "op_LessThanOrEqual";
            static fn op_LessThanOrEqual_int2_int2_0(lhs: crate::Unity::Mathematics::int2, rhs: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::bool2 = "op_LessThanOrEqual";
            static fn op_LessThan_i32_int2_2(lhs: i32, rhs: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::bool2 = "op_LessThan";
            static fn op_LessThan_int2_i32_1(lhs: crate::Unity::Mathematics::int2, rhs: i32) -> crate::Unity::Mathematics::bool2 = "op_LessThan";
            static fn op_LessThan_int2_int2_0(lhs: crate::Unity::Mathematics::int2, rhs: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::bool2 = "op_LessThan";
            static fn op_Modulus_i32_int2_2(lhs: i32, rhs: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::int2 = "op_Modulus";
            static fn op_Modulus_int2_i32_1(lhs: crate::Unity::Mathematics::int2, rhs: i32) -> crate::Unity::Mathematics::int2 = "op_Modulus";
            static fn op_Modulus_int2_int2_0(lhs: crate::Unity::Mathematics::int2, rhs: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::int2 = "op_Modulus";
            static fn op_Multiply_i32_int2_2(lhs: i32, rhs: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::int2 = "op_Multiply";
            static fn op_Multiply_int2_i32_1(lhs: crate::Unity::Mathematics::int2, rhs: i32) -> crate::Unity::Mathematics::int2 = "op_Multiply";
            static fn op_Multiply_int2_int2_0(lhs: crate::Unity::Mathematics::int2, rhs: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::int2 = "op_Multiply";
            static fn op_OnesComplement(val: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::int2;
            static fn op_RightShift(x: crate::Unity::Mathematics::int2, n: i32) -> crate::Unity::Mathematics::int2;
            static fn op_Subtraction_i32_int2_2(lhs: i32, rhs: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::int2 = "op_Subtraction";
            static fn op_Subtraction_int2_i32_1(lhs: crate::Unity::Mathematics::int2, rhs: i32) -> crate::Unity::Mathematics::int2 = "op_Subtraction";
            static fn op_Subtraction_int2_int2_0(lhs: crate::Unity::Mathematics::int2, rhs: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::int2 = "op_Subtraction";
            static fn op_UnaryNegation(val: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::int2;
            static fn op_UnaryPlus(val: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::int2;
            inst fn set_Item(index: i32, value: i32);
            inst fn set_xy(value: crate::Unity::Mathematics::int2);
            inst fn set_yx(value: crate::Unity::Mathematics::int2);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Mathematics+int2+DebuggerProxy")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "int2/DebuggerProxy", feature = "Unity+Mathematics+int2+DebuggerProxy")]
    class int2_DebuggerProxy: __il::Il2CppObject {
        fields {
            pub x: i32,
            pub y: i32,
        }
        methods {
            ctor fn New(v: crate::Unity::Mathematics::int2);
            inst fn _ctor(v: crate::Unity::Mathematics::int2) = ".ctor";
        }
    }
}

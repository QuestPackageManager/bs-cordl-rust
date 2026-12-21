use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Mathematics+double2")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "double2", feature = "Unity+Mathematics+double2")]
    struct double2 {
        implements {
            crate::System::IEquatable_1<crate::Unity::Mathematics::double2>,
            crate::System::IFormattable,
        }
        fields {
            pub x: f64,
            pub y: f64,
        }
        types {
            #[cfg(feature = "Unity+Mathematics+double2+DebuggerProxy")]
            pub DebuggerProxy = crate::Unity::Mathematics::double2_DebuggerProxy;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(o: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_double2_0(rhs: crate::Unity::Mathematics::double2) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider1(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor__cordl_bool3(v: bool) = ".ctor";
            inst fn _ctor_bool2_4(v: crate::Unity::Mathematics::bool2) = ".ctor";
            inst fn _ctor_double2_1(xy: crate::Unity::Mathematics::double2) = ".ctor";
            inst fn _ctor_f32_11(v: f32) = ".ctor";
            inst fn _ctor_f64_2(v: f64) = ".ctor";
            inst fn _ctor_f64_f64_0(x: f64, y: f64) = ".ctor";
            inst fn _ctor_float2_12(v: crate::Unity::Mathematics::float2) = ".ctor";
            inst fn _ctor_half2_10(v: crate::Unity::Mathematics::half2) = ".ctor";
            inst fn _ctor_half9(v: crate::Unity::Mathematics::half) = ".ctor";
            inst fn _ctor_i32_5(v: i32) = ".ctor";
            inst fn _ctor_int2_6(v: crate::Unity::Mathematics::int2) = ".ctor";
            inst fn _ctor_u32_7(v: u32) = ".ctor";
            inst fn _ctor_uint2_8(v: crate::Unity::Mathematics::uint2) = ".ctor";
            inst fn get_Item(index: i32) -> f64;
            inst fn get_xx() -> crate::Unity::Mathematics::double2;
            inst fn get_xxx() -> crate::Unity::Mathematics::double3;
            inst fn get_xxxx() -> crate::Unity::Mathematics::double4;
            inst fn get_xxxy() -> crate::Unity::Mathematics::double4;
            inst fn get_xxy() -> crate::Unity::Mathematics::double3;
            inst fn get_xxyx() -> crate::Unity::Mathematics::double4;
            inst fn get_xxyy() -> crate::Unity::Mathematics::double4;
            inst fn get_xy() -> crate::Unity::Mathematics::double2;
            inst fn get_xyx() -> crate::Unity::Mathematics::double3;
            inst fn get_xyxx() -> crate::Unity::Mathematics::double4;
            inst fn get_xyxy() -> crate::Unity::Mathematics::double4;
            inst fn get_xyy() -> crate::Unity::Mathematics::double3;
            inst fn get_xyyx() -> crate::Unity::Mathematics::double4;
            inst fn get_xyyy() -> crate::Unity::Mathematics::double4;
            inst fn get_yx() -> crate::Unity::Mathematics::double2;
            inst fn get_yxx() -> crate::Unity::Mathematics::double3;
            inst fn get_yxxx() -> crate::Unity::Mathematics::double4;
            inst fn get_yxxy() -> crate::Unity::Mathematics::double4;
            inst fn get_yxy() -> crate::Unity::Mathematics::double3;
            inst fn get_yxyx() -> crate::Unity::Mathematics::double4;
            inst fn get_yxyy() -> crate::Unity::Mathematics::double4;
            inst fn get_yy() -> crate::Unity::Mathematics::double2;
            inst fn get_yyx() -> crate::Unity::Mathematics::double3;
            inst fn get_yyxx() -> crate::Unity::Mathematics::double4;
            inst fn get_yyxy() -> crate::Unity::Mathematics::double4;
            inst fn get_yyy() -> crate::Unity::Mathematics::double3;
            inst fn get_yyyx() -> crate::Unity::Mathematics::double4;
            inst fn get_yyyy() -> crate::Unity::Mathematics::double4;
            static fn op_Addition_double2_double2_0(lhs: crate::Unity::Mathematics::double2, rhs: crate::Unity::Mathematics::double2) -> crate::Unity::Mathematics::double2 = "op_Addition";
            static fn op_Addition_double2_f64_1(lhs: crate::Unity::Mathematics::double2, rhs: f64) -> crate::Unity::Mathematics::double2 = "op_Addition";
            static fn op_Addition_f64_double2_2(lhs: f64, rhs: crate::Unity::Mathematics::double2) -> crate::Unity::Mathematics::double2 = "op_Addition";
            static fn op_Decrement(val: crate::Unity::Mathematics::double2) -> crate::Unity::Mathematics::double2;
            static fn op_Division_double2_double2_0(lhs: crate::Unity::Mathematics::double2, rhs: crate::Unity::Mathematics::double2) -> crate::Unity::Mathematics::double2 = "op_Division";
            static fn op_Division_double2_f64_1(lhs: crate::Unity::Mathematics::double2, rhs: f64) -> crate::Unity::Mathematics::double2 = "op_Division";
            static fn op_Division_f64_double2_2(lhs: f64, rhs: crate::Unity::Mathematics::double2) -> crate::Unity::Mathematics::double2 = "op_Division";
            static fn op_Equality_double2_double2_0(lhs: crate::Unity::Mathematics::double2, rhs: crate::Unity::Mathematics::double2) -> crate::Unity::Mathematics::bool2 = "op_Equality";
            static fn op_Equality_double2_f64_1(lhs: crate::Unity::Mathematics::double2, rhs: f64) -> crate::Unity::Mathematics::bool2 = "op_Equality";
            static fn op_Equality_f64_double2_2(lhs: f64, rhs: crate::Unity::Mathematics::double2) -> crate::Unity::Mathematics::bool2 = "op_Equality";
            static fn op_Explicit__cordl_bool0(v: bool) -> crate::Unity::Mathematics::double2 = "op_Explicit";
            static fn op_Explicit_bool2_1(v: crate::Unity::Mathematics::bool2) -> crate::Unity::Mathematics::double2 = "op_Explicit";
            static fn op_GreaterThanOrEqual_double2_double2_0(lhs: crate::Unity::Mathematics::double2, rhs: crate::Unity::Mathematics::double2) -> crate::Unity::Mathematics::bool2 = "op_GreaterThanOrEqual";
            static fn op_GreaterThanOrEqual_double2_f64_1(lhs: crate::Unity::Mathematics::double2, rhs: f64) -> crate::Unity::Mathematics::bool2 = "op_GreaterThanOrEqual";
            static fn op_GreaterThanOrEqual_f64_double2_2(lhs: f64, rhs: crate::Unity::Mathematics::double2) -> crate::Unity::Mathematics::bool2 = "op_GreaterThanOrEqual";
            static fn op_GreaterThan_double2_double2_0(lhs: crate::Unity::Mathematics::double2, rhs: crate::Unity::Mathematics::double2) -> crate::Unity::Mathematics::bool2 = "op_GreaterThan";
            static fn op_GreaterThan_double2_f64_1(lhs: crate::Unity::Mathematics::double2, rhs: f64) -> crate::Unity::Mathematics::bool2 = "op_GreaterThan";
            static fn op_GreaterThan_f64_double2_2(lhs: f64, rhs: crate::Unity::Mathematics::double2) -> crate::Unity::Mathematics::bool2 = "op_GreaterThan";
            static fn op_Implicit_f32_7(v: f32) -> crate::Unity::Mathematics::double2 = "op_Implicit";
            static fn op_Implicit_f64_0(v: f64) -> crate::Unity::Mathematics::double2 = "op_Implicit";
            static fn op_Implicit_float2_8(v: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::double2 = "op_Implicit";
            static fn op_Implicit_half2_6(v: crate::Unity::Mathematics::half2) -> crate::Unity::Mathematics::double2 = "op_Implicit";
            static fn op_Implicit_half5(v: crate::Unity::Mathematics::half) -> crate::Unity::Mathematics::double2 = "op_Implicit";
            static fn op_Implicit_i32_1(v: i32) -> crate::Unity::Mathematics::double2 = "op_Implicit";
            static fn op_Implicit_int2_2(v: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::double2 = "op_Implicit";
            static fn op_Implicit_u32_3(v: u32) -> crate::Unity::Mathematics::double2 = "op_Implicit";
            static fn op_Implicit_uint2_4(v: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::double2 = "op_Implicit";
            static fn op_Increment(val: crate::Unity::Mathematics::double2) -> crate::Unity::Mathematics::double2;
            static fn op_Inequality_double2_double2_0(lhs: crate::Unity::Mathematics::double2, rhs: crate::Unity::Mathematics::double2) -> crate::Unity::Mathematics::bool2 = "op_Inequality";
            static fn op_Inequality_double2_f64_1(lhs: crate::Unity::Mathematics::double2, rhs: f64) -> crate::Unity::Mathematics::bool2 = "op_Inequality";
            static fn op_Inequality_f64_double2_2(lhs: f64, rhs: crate::Unity::Mathematics::double2) -> crate::Unity::Mathematics::bool2 = "op_Inequality";
            static fn op_LessThanOrEqual_double2_double2_0(lhs: crate::Unity::Mathematics::double2, rhs: crate::Unity::Mathematics::double2) -> crate::Unity::Mathematics::bool2 = "op_LessThanOrEqual";
            static fn op_LessThanOrEqual_double2_f64_1(lhs: crate::Unity::Mathematics::double2, rhs: f64) -> crate::Unity::Mathematics::bool2 = "op_LessThanOrEqual";
            static fn op_LessThanOrEqual_f64_double2_2(lhs: f64, rhs: crate::Unity::Mathematics::double2) -> crate::Unity::Mathematics::bool2 = "op_LessThanOrEqual";
            static fn op_LessThan_double2_double2_0(lhs: crate::Unity::Mathematics::double2, rhs: crate::Unity::Mathematics::double2) -> crate::Unity::Mathematics::bool2 = "op_LessThan";
            static fn op_LessThan_double2_f64_1(lhs: crate::Unity::Mathematics::double2, rhs: f64) -> crate::Unity::Mathematics::bool2 = "op_LessThan";
            static fn op_LessThan_f64_double2_2(lhs: f64, rhs: crate::Unity::Mathematics::double2) -> crate::Unity::Mathematics::bool2 = "op_LessThan";
            static fn op_Modulus_double2_double2_0(lhs: crate::Unity::Mathematics::double2, rhs: crate::Unity::Mathematics::double2) -> crate::Unity::Mathematics::double2 = "op_Modulus";
            static fn op_Modulus_double2_f64_1(lhs: crate::Unity::Mathematics::double2, rhs: f64) -> crate::Unity::Mathematics::double2 = "op_Modulus";
            static fn op_Modulus_f64_double2_2(lhs: f64, rhs: crate::Unity::Mathematics::double2) -> crate::Unity::Mathematics::double2 = "op_Modulus";
            static fn op_Multiply_double2_double2_0(lhs: crate::Unity::Mathematics::double2, rhs: crate::Unity::Mathematics::double2) -> crate::Unity::Mathematics::double2 = "op_Multiply";
            static fn op_Multiply_double2_f64_1(lhs: crate::Unity::Mathematics::double2, rhs: f64) -> crate::Unity::Mathematics::double2 = "op_Multiply";
            static fn op_Multiply_f64_double2_2(lhs: f64, rhs: crate::Unity::Mathematics::double2) -> crate::Unity::Mathematics::double2 = "op_Multiply";
            static fn op_Subtraction_double2_double2_0(lhs: crate::Unity::Mathematics::double2, rhs: crate::Unity::Mathematics::double2) -> crate::Unity::Mathematics::double2 = "op_Subtraction";
            static fn op_Subtraction_double2_f64_1(lhs: crate::Unity::Mathematics::double2, rhs: f64) -> crate::Unity::Mathematics::double2 = "op_Subtraction";
            static fn op_Subtraction_f64_double2_2(lhs: f64, rhs: crate::Unity::Mathematics::double2) -> crate::Unity::Mathematics::double2 = "op_Subtraction";
            static fn op_UnaryNegation(val: crate::Unity::Mathematics::double2) -> crate::Unity::Mathematics::double2;
            static fn op_UnaryPlus(val: crate::Unity::Mathematics::double2) -> crate::Unity::Mathematics::double2;
            inst fn set_Item(index: i32, value: f64);
            inst fn set_xy(value: crate::Unity::Mathematics::double2);
            inst fn set_yx(value: crate::Unity::Mathematics::double2);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Mathematics+double2+DebuggerProxy")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "double2/DebuggerProxy", feature = "Unity+Mathematics+double2+DebuggerProxy")]
    class double2_DebuggerProxy: __il::Il2CppObject {
        fields {
            pub x: f64,
            pub y: f64,
        }
        methods {
            ctor fn New(v: crate::Unity::Mathematics::double2);
            inst fn _ctor(v: crate::Unity::Mathematics::double2) = ".ctor";
        }
    }
}

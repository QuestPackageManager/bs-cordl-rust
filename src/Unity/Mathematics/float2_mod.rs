use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Mathematics+float2")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "float2", feature = "Unity+Mathematics+float2")]
    struct float2 {
        implements {
            crate::System::IEquatable_1<crate::Unity::Mathematics::float2>,
            crate::System::IFormattable,
        }
        fields {
            pub x: f32,
            pub y: f32,
        }
        types {
            #[cfg(feature = "Unity+Mathematics+float2+DebuggerProxy")]
            pub DebuggerProxy = crate::Unity::Mathematics::float2_DebuggerProxy;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(o: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_float2_0(rhs: crate::Unity::Mathematics::float2) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider1(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor__cordl_bool3(v: bool) = ".ctor";
            inst fn _ctor_bool2_4(v: crate::Unity::Mathematics::bool2) = ".ctor";
            inst fn _ctor_double2_12(v: crate::Unity::Mathematics::double2) = ".ctor";
            inst fn _ctor_f32_2(v: f32) = ".ctor";
            inst fn _ctor_f32_f32_0(x: f32, y: f32) = ".ctor";
            inst fn _ctor_f64_11(v: f64) = ".ctor";
            inst fn _ctor_float2_1(xy: crate::Unity::Mathematics::float2) = ".ctor";
            inst fn _ctor_half2_10(v: crate::Unity::Mathematics::half2) = ".ctor";
            inst fn _ctor_half9(v: crate::Unity::Mathematics::half) = ".ctor";
            inst fn _ctor_i32_5(v: i32) = ".ctor";
            inst fn _ctor_int2_6(v: crate::Unity::Mathematics::int2) = ".ctor";
            inst fn _ctor_u32_7(v: u32) = ".ctor";
            inst fn _ctor_uint2_8(v: crate::Unity::Mathematics::uint2) = ".ctor";
            inst fn get_Item(index: i32) -> f32;
            inst fn get_xx() -> crate::Unity::Mathematics::float2;
            inst fn get_xxx() -> crate::Unity::Mathematics::float3;
            inst fn get_xxxx() -> crate::Unity::Mathematics::float4;
            inst fn get_xxxy() -> crate::Unity::Mathematics::float4;
            inst fn get_xxy() -> crate::Unity::Mathematics::float3;
            inst fn get_xxyx() -> crate::Unity::Mathematics::float4;
            inst fn get_xxyy() -> crate::Unity::Mathematics::float4;
            inst fn get_xy() -> crate::Unity::Mathematics::float2;
            inst fn get_xyx() -> crate::Unity::Mathematics::float3;
            inst fn get_xyxx() -> crate::Unity::Mathematics::float4;
            inst fn get_xyxy() -> crate::Unity::Mathematics::float4;
            inst fn get_xyy() -> crate::Unity::Mathematics::float3;
            inst fn get_xyyx() -> crate::Unity::Mathematics::float4;
            inst fn get_xyyy() -> crate::Unity::Mathematics::float4;
            inst fn get_yx() -> crate::Unity::Mathematics::float2;
            inst fn get_yxx() -> crate::Unity::Mathematics::float3;
            inst fn get_yxxx() -> crate::Unity::Mathematics::float4;
            inst fn get_yxxy() -> crate::Unity::Mathematics::float4;
            inst fn get_yxy() -> crate::Unity::Mathematics::float3;
            inst fn get_yxyx() -> crate::Unity::Mathematics::float4;
            inst fn get_yxyy() -> crate::Unity::Mathematics::float4;
            inst fn get_yy() -> crate::Unity::Mathematics::float2;
            inst fn get_yyx() -> crate::Unity::Mathematics::float3;
            inst fn get_yyxx() -> crate::Unity::Mathematics::float4;
            inst fn get_yyxy() -> crate::Unity::Mathematics::float4;
            inst fn get_yyy() -> crate::Unity::Mathematics::float3;
            inst fn get_yyyx() -> crate::Unity::Mathematics::float4;
            inst fn get_yyyy() -> crate::Unity::Mathematics::float4;
            static fn op_Addition_f32_float2_2(lhs: f32, rhs: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::float2 = "op_Addition";
            static fn op_Addition_float2_f32_1(lhs: crate::Unity::Mathematics::float2, rhs: f32) -> crate::Unity::Mathematics::float2 = "op_Addition";
            static fn op_Addition_float2_float2_0(lhs: crate::Unity::Mathematics::float2, rhs: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::float2 = "op_Addition";
            static fn op_Decrement(val: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::float2;
            static fn op_Division_f32_float2_2(lhs: f32, rhs: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::float2 = "op_Division";
            static fn op_Division_float2_f32_1(lhs: crate::Unity::Mathematics::float2, rhs: f32) -> crate::Unity::Mathematics::float2 = "op_Division";
            static fn op_Division_float2_float2_0(lhs: crate::Unity::Mathematics::float2, rhs: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::float2 = "op_Division";
            static fn op_Equality_f32_float2_2(lhs: f32, rhs: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::bool2 = "op_Equality";
            static fn op_Equality_float2_f32_1(lhs: crate::Unity::Mathematics::float2, rhs: f32) -> crate::Unity::Mathematics::bool2 = "op_Equality";
            static fn op_Equality_float2_float2_0(lhs: crate::Unity::Mathematics::float2, rhs: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::bool2 = "op_Equality";
            static fn op_Explicit__cordl_bool0(v: bool) -> crate::Unity::Mathematics::float2 = "op_Explicit";
            static fn op_Explicit_bool2_1(v: crate::Unity::Mathematics::bool2) -> crate::Unity::Mathematics::float2 = "op_Explicit";
            static fn op_Explicit_double2_3(v: crate::Unity::Mathematics::double2) -> crate::Unity::Mathematics::float2 = "op_Explicit";
            static fn op_Explicit_f64_2(v: f64) -> crate::Unity::Mathematics::float2 = "op_Explicit";
            static fn op_GreaterThanOrEqual_f32_float2_2(lhs: f32, rhs: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::bool2 = "op_GreaterThanOrEqual";
            static fn op_GreaterThanOrEqual_float2_f32_1(lhs: crate::Unity::Mathematics::float2, rhs: f32) -> crate::Unity::Mathematics::bool2 = "op_GreaterThanOrEqual";
            static fn op_GreaterThanOrEqual_float2_float2_0(lhs: crate::Unity::Mathematics::float2, rhs: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::bool2 = "op_GreaterThanOrEqual";
            static fn op_GreaterThan_f32_float2_2(lhs: f32, rhs: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::bool2 = "op_GreaterThan";
            static fn op_GreaterThan_float2_f32_1(lhs: crate::Unity::Mathematics::float2, rhs: f32) -> crate::Unity::Mathematics::bool2 = "op_GreaterThan";
            static fn op_GreaterThan_float2_float2_0(lhs: crate::Unity::Mathematics::float2, rhs: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::bool2 = "op_GreaterThan";
            static fn op_Implicit_Vector2_8(v: crate::UnityEngine::Vector2) -> crate::Unity::Mathematics::float2 = "op_Implicit";
            static fn op_Implicit_f32_0(v: f32) -> crate::Unity::Mathematics::float2 = "op_Implicit";
            static fn op_Implicit_float2_7(v: crate::Unity::Mathematics::float2) -> crate::UnityEngine::Vector2 = "op_Implicit";
            static fn op_Implicit_half2_6(v: crate::Unity::Mathematics::half2) -> crate::Unity::Mathematics::float2 = "op_Implicit";
            static fn op_Implicit_half5(v: crate::Unity::Mathematics::half) -> crate::Unity::Mathematics::float2 = "op_Implicit";
            static fn op_Implicit_i32_1(v: i32) -> crate::Unity::Mathematics::float2 = "op_Implicit";
            static fn op_Implicit_int2_2(v: crate::Unity::Mathematics::int2) -> crate::Unity::Mathematics::float2 = "op_Implicit";
            static fn op_Implicit_u32_3(v: u32) -> crate::Unity::Mathematics::float2 = "op_Implicit";
            static fn op_Implicit_uint2_4(v: crate::Unity::Mathematics::uint2) -> crate::Unity::Mathematics::float2 = "op_Implicit";
            static fn op_Increment(val: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::float2;
            static fn op_Inequality_f32_float2_2(lhs: f32, rhs: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::bool2 = "op_Inequality";
            static fn op_Inequality_float2_f32_1(lhs: crate::Unity::Mathematics::float2, rhs: f32) -> crate::Unity::Mathematics::bool2 = "op_Inequality";
            static fn op_Inequality_float2_float2_0(lhs: crate::Unity::Mathematics::float2, rhs: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::bool2 = "op_Inequality";
            static fn op_LessThanOrEqual_f32_float2_2(lhs: f32, rhs: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::bool2 = "op_LessThanOrEqual";
            static fn op_LessThanOrEqual_float2_f32_1(lhs: crate::Unity::Mathematics::float2, rhs: f32) -> crate::Unity::Mathematics::bool2 = "op_LessThanOrEqual";
            static fn op_LessThanOrEqual_float2_float2_0(lhs: crate::Unity::Mathematics::float2, rhs: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::bool2 = "op_LessThanOrEqual";
            static fn op_LessThan_f32_float2_2(lhs: f32, rhs: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::bool2 = "op_LessThan";
            static fn op_LessThan_float2_f32_1(lhs: crate::Unity::Mathematics::float2, rhs: f32) -> crate::Unity::Mathematics::bool2 = "op_LessThan";
            static fn op_LessThan_float2_float2_0(lhs: crate::Unity::Mathematics::float2, rhs: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::bool2 = "op_LessThan";
            static fn op_Modulus_f32_float2_2(lhs: f32, rhs: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::float2 = "op_Modulus";
            static fn op_Modulus_float2_f32_1(lhs: crate::Unity::Mathematics::float2, rhs: f32) -> crate::Unity::Mathematics::float2 = "op_Modulus";
            static fn op_Modulus_float2_float2_0(lhs: crate::Unity::Mathematics::float2, rhs: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::float2 = "op_Modulus";
            static fn op_Multiply_f32_float2_2(lhs: f32, rhs: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::float2 = "op_Multiply";
            static fn op_Multiply_float2_f32_1(lhs: crate::Unity::Mathematics::float2, rhs: f32) -> crate::Unity::Mathematics::float2 = "op_Multiply";
            static fn op_Multiply_float2_float2_0(lhs: crate::Unity::Mathematics::float2, rhs: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::float2 = "op_Multiply";
            static fn op_Subtraction_f32_float2_2(lhs: f32, rhs: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::float2 = "op_Subtraction";
            static fn op_Subtraction_float2_f32_1(lhs: crate::Unity::Mathematics::float2, rhs: f32) -> crate::Unity::Mathematics::float2 = "op_Subtraction";
            static fn op_Subtraction_float2_float2_0(lhs: crate::Unity::Mathematics::float2, rhs: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::float2 = "op_Subtraction";
            static fn op_UnaryNegation(val: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::float2;
            static fn op_UnaryPlus(val: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::float2;
            inst fn set_Item(index: i32, value: f32);
            inst fn set_xy(value: crate::Unity::Mathematics::float2);
            inst fn set_yx(value: crate::Unity::Mathematics::float2);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Mathematics+float2+DebuggerProxy")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "float2/DebuggerProxy", feature = "Unity+Mathematics+float2+DebuggerProxy")]
    class float2_DebuggerProxy: __il::Il2CppObject {
        fields {
            pub x: f32,
            pub y: f32,
        }
        methods {
            ctor fn New(v: crate::Unity::Mathematics::float2);
            inst fn _ctor(v: crate::Unity::Mathematics::float2) = ".ctor";
        }
    }
}

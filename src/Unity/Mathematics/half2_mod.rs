use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Mathematics+half2")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "half2", feature = "Unity+Mathematics+half2")]
    struct half2 {
        implements {
            crate::System::IEquatable_1<crate::Unity::Mathematics::half2>,
            crate::System::IFormattable,
        }
        fields {
            pub x: crate::Unity::Mathematics::half,
            pub y: crate::Unity::Mathematics::half,
        }
        types {
            #[cfg(feature = "Unity+Mathematics+half2+DebuggerProxy")]
            pub DebuggerProxy = crate::Unity::Mathematics::half2_DebuggerProxy;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(o: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_half2_0(rhs: crate::Unity::Mathematics::half2) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider1(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor_double2_6(v: crate::Unity::Mathematics::double2) = ".ctor";
            inst fn _ctor_f32_3(v: f32) = ".ctor";
            inst fn _ctor_f64_5(v: f64) = ".ctor";
            inst fn _ctor_float2_4(v: crate::Unity::Mathematics::float2) = ".ctor";
            inst fn _ctor_half2(v: crate::Unity::Mathematics::half) = ".ctor";
            inst fn _ctor_half2_1(xy: crate::Unity::Mathematics::half2) = ".ctor";
            inst fn _ctor_half_half0(x: crate::Unity::Mathematics::half, y: crate::Unity::Mathematics::half) = ".ctor";
            inst fn get_Item(index: i32) -> crate::Unity::Mathematics::half;
            inst fn get_xx() -> crate::Unity::Mathematics::half2;
            inst fn get_xxx() -> crate::Unity::Mathematics::half3;
            inst fn get_xxxx() -> crate::Unity::Mathematics::half4;
            inst fn get_xxxy() -> crate::Unity::Mathematics::half4;
            inst fn get_xxy() -> crate::Unity::Mathematics::half3;
            inst fn get_xxyx() -> crate::Unity::Mathematics::half4;
            inst fn get_xxyy() -> crate::Unity::Mathematics::half4;
            inst fn get_xy() -> crate::Unity::Mathematics::half2;
            inst fn get_xyx() -> crate::Unity::Mathematics::half3;
            inst fn get_xyxx() -> crate::Unity::Mathematics::half4;
            inst fn get_xyxy() -> crate::Unity::Mathematics::half4;
            inst fn get_xyy() -> crate::Unity::Mathematics::half3;
            inst fn get_xyyx() -> crate::Unity::Mathematics::half4;
            inst fn get_xyyy() -> crate::Unity::Mathematics::half4;
            inst fn get_yx() -> crate::Unity::Mathematics::half2;
            inst fn get_yxx() -> crate::Unity::Mathematics::half3;
            inst fn get_yxxx() -> crate::Unity::Mathematics::half4;
            inst fn get_yxxy() -> crate::Unity::Mathematics::half4;
            inst fn get_yxy() -> crate::Unity::Mathematics::half3;
            inst fn get_yxyx() -> crate::Unity::Mathematics::half4;
            inst fn get_yxyy() -> crate::Unity::Mathematics::half4;
            inst fn get_yy() -> crate::Unity::Mathematics::half2;
            inst fn get_yyx() -> crate::Unity::Mathematics::half3;
            inst fn get_yyxx() -> crate::Unity::Mathematics::half4;
            inst fn get_yyxy() -> crate::Unity::Mathematics::half4;
            inst fn get_yyy() -> crate::Unity::Mathematics::half3;
            inst fn get_yyyx() -> crate::Unity::Mathematics::half4;
            inst fn get_yyyy() -> crate::Unity::Mathematics::half4;
            static fn op_Equality_half2_half1(lhs: crate::Unity::Mathematics::half2, rhs: crate::Unity::Mathematics::half) -> crate::Unity::Mathematics::bool2 = "op_Equality";
            static fn op_Equality_half2_half2_0(lhs: crate::Unity::Mathematics::half2, rhs: crate::Unity::Mathematics::half2) -> crate::Unity::Mathematics::bool2 = "op_Equality";
            static fn op_Equality_half_half2_2(lhs: crate::Unity::Mathematics::half, rhs: crate::Unity::Mathematics::half2) -> crate::Unity::Mathematics::bool2 = "op_Equality";
            static fn op_Explicit_double2_3(v: crate::Unity::Mathematics::double2) -> crate::Unity::Mathematics::half2 = "op_Explicit";
            static fn op_Explicit_f32_0(v: f32) -> crate::Unity::Mathematics::half2 = "op_Explicit";
            static fn op_Explicit_f64_2(v: f64) -> crate::Unity::Mathematics::half2 = "op_Explicit";
            static fn op_Explicit_float2_1(v: crate::Unity::Mathematics::float2) -> crate::Unity::Mathematics::half2 = "op_Explicit";
            static fn op_Implicit(v: crate::Unity::Mathematics::half) -> crate::Unity::Mathematics::half2;
            static fn op_Inequality_half2_half1(lhs: crate::Unity::Mathematics::half2, rhs: crate::Unity::Mathematics::half) -> crate::Unity::Mathematics::bool2 = "op_Inequality";
            static fn op_Inequality_half2_half2_0(lhs: crate::Unity::Mathematics::half2, rhs: crate::Unity::Mathematics::half2) -> crate::Unity::Mathematics::bool2 = "op_Inequality";
            static fn op_Inequality_half_half2_2(lhs: crate::Unity::Mathematics::half, rhs: crate::Unity::Mathematics::half2) -> crate::Unity::Mathematics::bool2 = "op_Inequality";
            inst fn set_Item(index: i32, value: crate::Unity::Mathematics::half);
            inst fn set_xy(value: crate::Unity::Mathematics::half2);
            inst fn set_yx(value: crate::Unity::Mathematics::half2);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Mathematics+half2+DebuggerProxy")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "half2/DebuggerProxy", feature = "Unity+Mathematics+half2+DebuggerProxy")]
    class half2_DebuggerProxy: __il::Il2CppObject {
        fields {
            pub x: crate::Unity::Mathematics::half,
            pub y: crate::Unity::Mathematics::half,
        }
        methods {
            ctor fn New(v: crate::Unity::Mathematics::half2);
            inst fn _ctor(v: crate::Unity::Mathematics::half2) = ".ctor";
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Mathematics+half3")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "half3", feature = "Unity+Mathematics+half3")]
    struct half3 {
        implements {
            crate::System::IEquatable_1<crate::Unity::Mathematics::half3>,
            crate::System::IFormattable,
        }
        fields {
            pub x: crate::Unity::Mathematics::half,
            pub y: crate::Unity::Mathematics::half,
            pub z: crate::Unity::Mathematics::half,
        }
        types {
            #[cfg(feature = "Unity+Mathematics+half3+DebuggerProxy")]
            pub DebuggerProxy = crate::Unity::Mathematics::half3_DebuggerProxy;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(o: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_half3_0(rhs: crate::Unity::Mathematics::half3) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider1(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor_double3_8(v: crate::Unity::Mathematics::double3) = ".ctor";
            inst fn _ctor_f32_5(v: f32) = ".ctor";
            inst fn _ctor_f64_7(v: f64) = ".ctor";
            inst fn _ctor_float3_6(v: crate::Unity::Mathematics::float3) = ".ctor";
            inst fn _ctor_half2_half2(xy: crate::Unity::Mathematics::half2, z: crate::Unity::Mathematics::half) = ".ctor";
            inst fn _ctor_half3_3(xyz: crate::Unity::Mathematics::half3) = ".ctor";
            inst fn _ctor_half4(v: crate::Unity::Mathematics::half) = ".ctor";
            inst fn _ctor_half_half2_1(x: crate::Unity::Mathematics::half, yz: crate::Unity::Mathematics::half2) = ".ctor";
            inst fn _ctor_half_half_half0(x: crate::Unity::Mathematics::half, y: crate::Unity::Mathematics::half, z: crate::Unity::Mathematics::half) = ".ctor";
            inst fn get_Item(index: i32) -> crate::Unity::Mathematics::half;
            inst fn get_xx() -> crate::Unity::Mathematics::half2;
            inst fn get_xxx() -> crate::Unity::Mathematics::half3;
            inst fn get_xxxx() -> crate::Unity::Mathematics::half4;
            inst fn get_xxxy() -> crate::Unity::Mathematics::half4;
            inst fn get_xxxz() -> crate::Unity::Mathematics::half4;
            inst fn get_xxy() -> crate::Unity::Mathematics::half3;
            inst fn get_xxyx() -> crate::Unity::Mathematics::half4;
            inst fn get_xxyy() -> crate::Unity::Mathematics::half4;
            inst fn get_xxyz() -> crate::Unity::Mathematics::half4;
            inst fn get_xxz() -> crate::Unity::Mathematics::half3;
            inst fn get_xxzx() -> crate::Unity::Mathematics::half4;
            inst fn get_xxzy() -> crate::Unity::Mathematics::half4;
            inst fn get_xxzz() -> crate::Unity::Mathematics::half4;
            inst fn get_xy() -> crate::Unity::Mathematics::half2;
            inst fn get_xyx() -> crate::Unity::Mathematics::half3;
            inst fn get_xyxx() -> crate::Unity::Mathematics::half4;
            inst fn get_xyxy() -> crate::Unity::Mathematics::half4;
            inst fn get_xyxz() -> crate::Unity::Mathematics::half4;
            inst fn get_xyy() -> crate::Unity::Mathematics::half3;
            inst fn get_xyyx() -> crate::Unity::Mathematics::half4;
            inst fn get_xyyy() -> crate::Unity::Mathematics::half4;
            inst fn get_xyyz() -> crate::Unity::Mathematics::half4;
            inst fn get_xyz() -> crate::Unity::Mathematics::half3;
            inst fn get_xyzx() -> crate::Unity::Mathematics::half4;
            inst fn get_xyzy() -> crate::Unity::Mathematics::half4;
            inst fn get_xyzz() -> crate::Unity::Mathematics::half4;
            inst fn get_xz() -> crate::Unity::Mathematics::half2;
            inst fn get_xzx() -> crate::Unity::Mathematics::half3;
            inst fn get_xzxx() -> crate::Unity::Mathematics::half4;
            inst fn get_xzxy() -> crate::Unity::Mathematics::half4;
            inst fn get_xzxz() -> crate::Unity::Mathematics::half4;
            inst fn get_xzy() -> crate::Unity::Mathematics::half3;
            inst fn get_xzyx() -> crate::Unity::Mathematics::half4;
            inst fn get_xzyy() -> crate::Unity::Mathematics::half4;
            inst fn get_xzyz() -> crate::Unity::Mathematics::half4;
            inst fn get_xzz() -> crate::Unity::Mathematics::half3;
            inst fn get_xzzx() -> crate::Unity::Mathematics::half4;
            inst fn get_xzzy() -> crate::Unity::Mathematics::half4;
            inst fn get_xzzz() -> crate::Unity::Mathematics::half4;
            inst fn get_yx() -> crate::Unity::Mathematics::half2;
            inst fn get_yxx() -> crate::Unity::Mathematics::half3;
            inst fn get_yxxx() -> crate::Unity::Mathematics::half4;
            inst fn get_yxxy() -> crate::Unity::Mathematics::half4;
            inst fn get_yxxz() -> crate::Unity::Mathematics::half4;
            inst fn get_yxy() -> crate::Unity::Mathematics::half3;
            inst fn get_yxyx() -> crate::Unity::Mathematics::half4;
            inst fn get_yxyy() -> crate::Unity::Mathematics::half4;
            inst fn get_yxyz() -> crate::Unity::Mathematics::half4;
            inst fn get_yxz() -> crate::Unity::Mathematics::half3;
            inst fn get_yxzx() -> crate::Unity::Mathematics::half4;
            inst fn get_yxzy() -> crate::Unity::Mathematics::half4;
            inst fn get_yxzz() -> crate::Unity::Mathematics::half4;
            inst fn get_yy() -> crate::Unity::Mathematics::half2;
            inst fn get_yyx() -> crate::Unity::Mathematics::half3;
            inst fn get_yyxx() -> crate::Unity::Mathematics::half4;
            inst fn get_yyxy() -> crate::Unity::Mathematics::half4;
            inst fn get_yyxz() -> crate::Unity::Mathematics::half4;
            inst fn get_yyy() -> crate::Unity::Mathematics::half3;
            inst fn get_yyyx() -> crate::Unity::Mathematics::half4;
            inst fn get_yyyy() -> crate::Unity::Mathematics::half4;
            inst fn get_yyyz() -> crate::Unity::Mathematics::half4;
            inst fn get_yyz() -> crate::Unity::Mathematics::half3;
            inst fn get_yyzx() -> crate::Unity::Mathematics::half4;
            inst fn get_yyzy() -> crate::Unity::Mathematics::half4;
            inst fn get_yyzz() -> crate::Unity::Mathematics::half4;
            inst fn get_yz() -> crate::Unity::Mathematics::half2;
            inst fn get_yzx() -> crate::Unity::Mathematics::half3;
            inst fn get_yzxx() -> crate::Unity::Mathematics::half4;
            inst fn get_yzxy() -> crate::Unity::Mathematics::half4;
            inst fn get_yzxz() -> crate::Unity::Mathematics::half4;
            inst fn get_yzy() -> crate::Unity::Mathematics::half3;
            inst fn get_yzyx() -> crate::Unity::Mathematics::half4;
            inst fn get_yzyy() -> crate::Unity::Mathematics::half4;
            inst fn get_yzyz() -> crate::Unity::Mathematics::half4;
            inst fn get_yzz() -> crate::Unity::Mathematics::half3;
            inst fn get_yzzx() -> crate::Unity::Mathematics::half4;
            inst fn get_yzzy() -> crate::Unity::Mathematics::half4;
            inst fn get_yzzz() -> crate::Unity::Mathematics::half4;
            inst fn get_zx() -> crate::Unity::Mathematics::half2;
            inst fn get_zxx() -> crate::Unity::Mathematics::half3;
            inst fn get_zxxx() -> crate::Unity::Mathematics::half4;
            inst fn get_zxxy() -> crate::Unity::Mathematics::half4;
            inst fn get_zxxz() -> crate::Unity::Mathematics::half4;
            inst fn get_zxy() -> crate::Unity::Mathematics::half3;
            inst fn get_zxyx() -> crate::Unity::Mathematics::half4;
            inst fn get_zxyy() -> crate::Unity::Mathematics::half4;
            inst fn get_zxyz() -> crate::Unity::Mathematics::half4;
            inst fn get_zxz() -> crate::Unity::Mathematics::half3;
            inst fn get_zxzx() -> crate::Unity::Mathematics::half4;
            inst fn get_zxzy() -> crate::Unity::Mathematics::half4;
            inst fn get_zxzz() -> crate::Unity::Mathematics::half4;
            inst fn get_zy() -> crate::Unity::Mathematics::half2;
            inst fn get_zyx() -> crate::Unity::Mathematics::half3;
            inst fn get_zyxx() -> crate::Unity::Mathematics::half4;
            inst fn get_zyxy() -> crate::Unity::Mathematics::half4;
            inst fn get_zyxz() -> crate::Unity::Mathematics::half4;
            inst fn get_zyy() -> crate::Unity::Mathematics::half3;
            inst fn get_zyyx() -> crate::Unity::Mathematics::half4;
            inst fn get_zyyy() -> crate::Unity::Mathematics::half4;
            inst fn get_zyyz() -> crate::Unity::Mathematics::half4;
            inst fn get_zyz() -> crate::Unity::Mathematics::half3;
            inst fn get_zyzx() -> crate::Unity::Mathematics::half4;
            inst fn get_zyzy() -> crate::Unity::Mathematics::half4;
            inst fn get_zyzz() -> crate::Unity::Mathematics::half4;
            inst fn get_zz() -> crate::Unity::Mathematics::half2;
            inst fn get_zzx() -> crate::Unity::Mathematics::half3;
            inst fn get_zzxx() -> crate::Unity::Mathematics::half4;
            inst fn get_zzxy() -> crate::Unity::Mathematics::half4;
            inst fn get_zzxz() -> crate::Unity::Mathematics::half4;
            inst fn get_zzy() -> crate::Unity::Mathematics::half3;
            inst fn get_zzyx() -> crate::Unity::Mathematics::half4;
            inst fn get_zzyy() -> crate::Unity::Mathematics::half4;
            inst fn get_zzyz() -> crate::Unity::Mathematics::half4;
            inst fn get_zzz() -> crate::Unity::Mathematics::half3;
            inst fn get_zzzx() -> crate::Unity::Mathematics::half4;
            inst fn get_zzzy() -> crate::Unity::Mathematics::half4;
            inst fn get_zzzz() -> crate::Unity::Mathematics::half4;
            static fn op_Equality_half3_half1(lhs: crate::Unity::Mathematics::half3, rhs: crate::Unity::Mathematics::half) -> crate::Unity::Mathematics::bool3 = "op_Equality";
            static fn op_Equality_half3_half3_0(lhs: crate::Unity::Mathematics::half3, rhs: crate::Unity::Mathematics::half3) -> crate::Unity::Mathematics::bool3 = "op_Equality";
            static fn op_Equality_half_half3_2(lhs: crate::Unity::Mathematics::half, rhs: crate::Unity::Mathematics::half3) -> crate::Unity::Mathematics::bool3 = "op_Equality";
            static fn op_Explicit_double3_3(v: crate::Unity::Mathematics::double3) -> crate::Unity::Mathematics::half3 = "op_Explicit";
            static fn op_Explicit_f32_0(v: f32) -> crate::Unity::Mathematics::half3 = "op_Explicit";
            static fn op_Explicit_f64_2(v: f64) -> crate::Unity::Mathematics::half3 = "op_Explicit";
            static fn op_Explicit_float3_1(v: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::half3 = "op_Explicit";
            static fn op_Implicit(v: crate::Unity::Mathematics::half) -> crate::Unity::Mathematics::half3;
            static fn op_Inequality_half3_half1(lhs: crate::Unity::Mathematics::half3, rhs: crate::Unity::Mathematics::half) -> crate::Unity::Mathematics::bool3 = "op_Inequality";
            static fn op_Inequality_half3_half3_0(lhs: crate::Unity::Mathematics::half3, rhs: crate::Unity::Mathematics::half3) -> crate::Unity::Mathematics::bool3 = "op_Inequality";
            static fn op_Inequality_half_half3_2(lhs: crate::Unity::Mathematics::half, rhs: crate::Unity::Mathematics::half3) -> crate::Unity::Mathematics::bool3 = "op_Inequality";
            inst fn set_Item(index: i32, value: crate::Unity::Mathematics::half);
            inst fn set_xy(value: crate::Unity::Mathematics::half2);
            inst fn set_xyz(value: crate::Unity::Mathematics::half3);
            inst fn set_xz(value: crate::Unity::Mathematics::half2);
            inst fn set_xzy(value: crate::Unity::Mathematics::half3);
            inst fn set_yx(value: crate::Unity::Mathematics::half2);
            inst fn set_yxz(value: crate::Unity::Mathematics::half3);
            inst fn set_yz(value: crate::Unity::Mathematics::half2);
            inst fn set_yzx(value: crate::Unity::Mathematics::half3);
            inst fn set_zx(value: crate::Unity::Mathematics::half2);
            inst fn set_zxy(value: crate::Unity::Mathematics::half3);
            inst fn set_zy(value: crate::Unity::Mathematics::half2);
            inst fn set_zyx(value: crate::Unity::Mathematics::half3);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Mathematics+half3+DebuggerProxy")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "half3/DebuggerProxy", feature = "Unity+Mathematics+half3+DebuggerProxy")]
    class half3_DebuggerProxy: __il::Il2CppObject {
        fields {
            pub x: crate::Unity::Mathematics::half,
            pub y: crate::Unity::Mathematics::half,
            pub z: crate::Unity::Mathematics::half,
        }
        methods {
            ctor fn New(v: crate::Unity::Mathematics::half3);
            inst fn _ctor(v: crate::Unity::Mathematics::half3) = ".ctor";
        }
    }
}

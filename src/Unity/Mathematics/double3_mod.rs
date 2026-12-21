use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Mathematics+double3")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "double3", feature = "Unity+Mathematics+double3")]
    struct double3 {
        implements {
            crate::System::IEquatable_1<crate::Unity::Mathematics::double3>,
            crate::System::IFormattable,
        }
        fields {
            pub x: f64,
            pub y: f64,
            pub z: f64,
        }
        types {
            #[cfg(feature = "Unity+Mathematics+double3+DebuggerProxy")]
            pub DebuggerProxy = crate::Unity::Mathematics::double3_DebuggerProxy;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(o: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_double3_0(rhs: crate::Unity::Mathematics::double3) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider1(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor__cordl_bool5(v: bool) = ".ctor";
            inst fn _ctor_bool3_6(v: crate::Unity::Mathematics::bool3) = ".ctor";
            inst fn _ctor_double2_f64_2(xy: crate::Unity::Mathematics::double2, z: f64) = ".ctor";
            inst fn _ctor_double3_3(xyz: crate::Unity::Mathematics::double3) = ".ctor";
            inst fn _ctor_f32_13(v: f32) = ".ctor";
            inst fn _ctor_f64_4(v: f64) = ".ctor";
            inst fn _ctor_f64_double2_1(x: f64, yz: crate::Unity::Mathematics::double2) = ".ctor";
            inst fn _ctor_f64_f64_f64_0(x: f64, y: f64, z: f64) = ".ctor";
            inst fn _ctor_float3_14(v: crate::Unity::Mathematics::float3) = ".ctor";
            inst fn _ctor_half11(v: crate::Unity::Mathematics::half) = ".ctor";
            inst fn _ctor_half3_12(v: crate::Unity::Mathematics::half3) = ".ctor";
            inst fn _ctor_i32_7(v: i32) = ".ctor";
            inst fn _ctor_int3_8(v: crate::Unity::Mathematics::int3) = ".ctor";
            inst fn _ctor_u32_9(v: u32) = ".ctor";
            inst fn _ctor_uint3_10(v: crate::Unity::Mathematics::uint3) = ".ctor";
            inst fn get_Item(index: i32) -> f64;
            inst fn get_xx() -> crate::Unity::Mathematics::double2;
            inst fn get_xxx() -> crate::Unity::Mathematics::double3;
            inst fn get_xxxx() -> crate::Unity::Mathematics::double4;
            inst fn get_xxxy() -> crate::Unity::Mathematics::double4;
            inst fn get_xxxz() -> crate::Unity::Mathematics::double4;
            inst fn get_xxy() -> crate::Unity::Mathematics::double3;
            inst fn get_xxyx() -> crate::Unity::Mathematics::double4;
            inst fn get_xxyy() -> crate::Unity::Mathematics::double4;
            inst fn get_xxyz() -> crate::Unity::Mathematics::double4;
            inst fn get_xxz() -> crate::Unity::Mathematics::double3;
            inst fn get_xxzx() -> crate::Unity::Mathematics::double4;
            inst fn get_xxzy() -> crate::Unity::Mathematics::double4;
            inst fn get_xxzz() -> crate::Unity::Mathematics::double4;
            inst fn get_xy() -> crate::Unity::Mathematics::double2;
            inst fn get_xyx() -> crate::Unity::Mathematics::double3;
            inst fn get_xyxx() -> crate::Unity::Mathematics::double4;
            inst fn get_xyxy() -> crate::Unity::Mathematics::double4;
            inst fn get_xyxz() -> crate::Unity::Mathematics::double4;
            inst fn get_xyy() -> crate::Unity::Mathematics::double3;
            inst fn get_xyyx() -> crate::Unity::Mathematics::double4;
            inst fn get_xyyy() -> crate::Unity::Mathematics::double4;
            inst fn get_xyyz() -> crate::Unity::Mathematics::double4;
            inst fn get_xyz() -> crate::Unity::Mathematics::double3;
            inst fn get_xyzx() -> crate::Unity::Mathematics::double4;
            inst fn get_xyzy() -> crate::Unity::Mathematics::double4;
            inst fn get_xyzz() -> crate::Unity::Mathematics::double4;
            inst fn get_xz() -> crate::Unity::Mathematics::double2;
            inst fn get_xzx() -> crate::Unity::Mathematics::double3;
            inst fn get_xzxx() -> crate::Unity::Mathematics::double4;
            inst fn get_xzxy() -> crate::Unity::Mathematics::double4;
            inst fn get_xzxz() -> crate::Unity::Mathematics::double4;
            inst fn get_xzy() -> crate::Unity::Mathematics::double3;
            inst fn get_xzyx() -> crate::Unity::Mathematics::double4;
            inst fn get_xzyy() -> crate::Unity::Mathematics::double4;
            inst fn get_xzyz() -> crate::Unity::Mathematics::double4;
            inst fn get_xzz() -> crate::Unity::Mathematics::double3;
            inst fn get_xzzx() -> crate::Unity::Mathematics::double4;
            inst fn get_xzzy() -> crate::Unity::Mathematics::double4;
            inst fn get_xzzz() -> crate::Unity::Mathematics::double4;
            inst fn get_yx() -> crate::Unity::Mathematics::double2;
            inst fn get_yxx() -> crate::Unity::Mathematics::double3;
            inst fn get_yxxx() -> crate::Unity::Mathematics::double4;
            inst fn get_yxxy() -> crate::Unity::Mathematics::double4;
            inst fn get_yxxz() -> crate::Unity::Mathematics::double4;
            inst fn get_yxy() -> crate::Unity::Mathematics::double3;
            inst fn get_yxyx() -> crate::Unity::Mathematics::double4;
            inst fn get_yxyy() -> crate::Unity::Mathematics::double4;
            inst fn get_yxyz() -> crate::Unity::Mathematics::double4;
            inst fn get_yxz() -> crate::Unity::Mathematics::double3;
            inst fn get_yxzx() -> crate::Unity::Mathematics::double4;
            inst fn get_yxzy() -> crate::Unity::Mathematics::double4;
            inst fn get_yxzz() -> crate::Unity::Mathematics::double4;
            inst fn get_yy() -> crate::Unity::Mathematics::double2;
            inst fn get_yyx() -> crate::Unity::Mathematics::double3;
            inst fn get_yyxx() -> crate::Unity::Mathematics::double4;
            inst fn get_yyxy() -> crate::Unity::Mathematics::double4;
            inst fn get_yyxz() -> crate::Unity::Mathematics::double4;
            inst fn get_yyy() -> crate::Unity::Mathematics::double3;
            inst fn get_yyyx() -> crate::Unity::Mathematics::double4;
            inst fn get_yyyy() -> crate::Unity::Mathematics::double4;
            inst fn get_yyyz() -> crate::Unity::Mathematics::double4;
            inst fn get_yyz() -> crate::Unity::Mathematics::double3;
            inst fn get_yyzx() -> crate::Unity::Mathematics::double4;
            inst fn get_yyzy() -> crate::Unity::Mathematics::double4;
            inst fn get_yyzz() -> crate::Unity::Mathematics::double4;
            inst fn get_yz() -> crate::Unity::Mathematics::double2;
            inst fn get_yzx() -> crate::Unity::Mathematics::double3;
            inst fn get_yzxx() -> crate::Unity::Mathematics::double4;
            inst fn get_yzxy() -> crate::Unity::Mathematics::double4;
            inst fn get_yzxz() -> crate::Unity::Mathematics::double4;
            inst fn get_yzy() -> crate::Unity::Mathematics::double3;
            inst fn get_yzyx() -> crate::Unity::Mathematics::double4;
            inst fn get_yzyy() -> crate::Unity::Mathematics::double4;
            inst fn get_yzyz() -> crate::Unity::Mathematics::double4;
            inst fn get_yzz() -> crate::Unity::Mathematics::double3;
            inst fn get_yzzx() -> crate::Unity::Mathematics::double4;
            inst fn get_yzzy() -> crate::Unity::Mathematics::double4;
            inst fn get_yzzz() -> crate::Unity::Mathematics::double4;
            inst fn get_zx() -> crate::Unity::Mathematics::double2;
            inst fn get_zxx() -> crate::Unity::Mathematics::double3;
            inst fn get_zxxx() -> crate::Unity::Mathematics::double4;
            inst fn get_zxxy() -> crate::Unity::Mathematics::double4;
            inst fn get_zxxz() -> crate::Unity::Mathematics::double4;
            inst fn get_zxy() -> crate::Unity::Mathematics::double3;
            inst fn get_zxyx() -> crate::Unity::Mathematics::double4;
            inst fn get_zxyy() -> crate::Unity::Mathematics::double4;
            inst fn get_zxyz() -> crate::Unity::Mathematics::double4;
            inst fn get_zxz() -> crate::Unity::Mathematics::double3;
            inst fn get_zxzx() -> crate::Unity::Mathematics::double4;
            inst fn get_zxzy() -> crate::Unity::Mathematics::double4;
            inst fn get_zxzz() -> crate::Unity::Mathematics::double4;
            inst fn get_zy() -> crate::Unity::Mathematics::double2;
            inst fn get_zyx() -> crate::Unity::Mathematics::double3;
            inst fn get_zyxx() -> crate::Unity::Mathematics::double4;
            inst fn get_zyxy() -> crate::Unity::Mathematics::double4;
            inst fn get_zyxz() -> crate::Unity::Mathematics::double4;
            inst fn get_zyy() -> crate::Unity::Mathematics::double3;
            inst fn get_zyyx() -> crate::Unity::Mathematics::double4;
            inst fn get_zyyy() -> crate::Unity::Mathematics::double4;
            inst fn get_zyyz() -> crate::Unity::Mathematics::double4;
            inst fn get_zyz() -> crate::Unity::Mathematics::double3;
            inst fn get_zyzx() -> crate::Unity::Mathematics::double4;
            inst fn get_zyzy() -> crate::Unity::Mathematics::double4;
            inst fn get_zyzz() -> crate::Unity::Mathematics::double4;
            inst fn get_zz() -> crate::Unity::Mathematics::double2;
            inst fn get_zzx() -> crate::Unity::Mathematics::double3;
            inst fn get_zzxx() -> crate::Unity::Mathematics::double4;
            inst fn get_zzxy() -> crate::Unity::Mathematics::double4;
            inst fn get_zzxz() -> crate::Unity::Mathematics::double4;
            inst fn get_zzy() -> crate::Unity::Mathematics::double3;
            inst fn get_zzyx() -> crate::Unity::Mathematics::double4;
            inst fn get_zzyy() -> crate::Unity::Mathematics::double4;
            inst fn get_zzyz() -> crate::Unity::Mathematics::double4;
            inst fn get_zzz() -> crate::Unity::Mathematics::double3;
            inst fn get_zzzx() -> crate::Unity::Mathematics::double4;
            inst fn get_zzzy() -> crate::Unity::Mathematics::double4;
            inst fn get_zzzz() -> crate::Unity::Mathematics::double4;
            static fn op_Addition_double3_double3_0(lhs: crate::Unity::Mathematics::double3, rhs: crate::Unity::Mathematics::double3) -> crate::Unity::Mathematics::double3 = "op_Addition";
            static fn op_Addition_double3_f64_1(lhs: crate::Unity::Mathematics::double3, rhs: f64) -> crate::Unity::Mathematics::double3 = "op_Addition";
            static fn op_Addition_f64_double3_2(lhs: f64, rhs: crate::Unity::Mathematics::double3) -> crate::Unity::Mathematics::double3 = "op_Addition";
            static fn op_Decrement(val: crate::Unity::Mathematics::double3) -> crate::Unity::Mathematics::double3;
            static fn op_Division_double3_double3_0(lhs: crate::Unity::Mathematics::double3, rhs: crate::Unity::Mathematics::double3) -> crate::Unity::Mathematics::double3 = "op_Division";
            static fn op_Division_double3_f64_1(lhs: crate::Unity::Mathematics::double3, rhs: f64) -> crate::Unity::Mathematics::double3 = "op_Division";
            static fn op_Division_f64_double3_2(lhs: f64, rhs: crate::Unity::Mathematics::double3) -> crate::Unity::Mathematics::double3 = "op_Division";
            static fn op_Equality_double3_double3_0(lhs: crate::Unity::Mathematics::double3, rhs: crate::Unity::Mathematics::double3) -> crate::Unity::Mathematics::bool3 = "op_Equality";
            static fn op_Equality_double3_f64_1(lhs: crate::Unity::Mathematics::double3, rhs: f64) -> crate::Unity::Mathematics::bool3 = "op_Equality";
            static fn op_Equality_f64_double3_2(lhs: f64, rhs: crate::Unity::Mathematics::double3) -> crate::Unity::Mathematics::bool3 = "op_Equality";
            static fn op_Explicit__cordl_bool0(v: bool) -> crate::Unity::Mathematics::double3 = "op_Explicit";
            static fn op_Explicit_bool3_1(v: crate::Unity::Mathematics::bool3) -> crate::Unity::Mathematics::double3 = "op_Explicit";
            static fn op_GreaterThanOrEqual_double3_double3_0(lhs: crate::Unity::Mathematics::double3, rhs: crate::Unity::Mathematics::double3) -> crate::Unity::Mathematics::bool3 = "op_GreaterThanOrEqual";
            static fn op_GreaterThanOrEqual_double3_f64_1(lhs: crate::Unity::Mathematics::double3, rhs: f64) -> crate::Unity::Mathematics::bool3 = "op_GreaterThanOrEqual";
            static fn op_GreaterThanOrEqual_f64_double3_2(lhs: f64, rhs: crate::Unity::Mathematics::double3) -> crate::Unity::Mathematics::bool3 = "op_GreaterThanOrEqual";
            static fn op_GreaterThan_double3_double3_0(lhs: crate::Unity::Mathematics::double3, rhs: crate::Unity::Mathematics::double3) -> crate::Unity::Mathematics::bool3 = "op_GreaterThan";
            static fn op_GreaterThan_double3_f64_1(lhs: crate::Unity::Mathematics::double3, rhs: f64) -> crate::Unity::Mathematics::bool3 = "op_GreaterThan";
            static fn op_GreaterThan_f64_double3_2(lhs: f64, rhs: crate::Unity::Mathematics::double3) -> crate::Unity::Mathematics::bool3 = "op_GreaterThan";
            static fn op_Implicit_f32_7(v: f32) -> crate::Unity::Mathematics::double3 = "op_Implicit";
            static fn op_Implicit_f64_0(v: f64) -> crate::Unity::Mathematics::double3 = "op_Implicit";
            static fn op_Implicit_float3_8(v: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::double3 = "op_Implicit";
            static fn op_Implicit_half3_6(v: crate::Unity::Mathematics::half3) -> crate::Unity::Mathematics::double3 = "op_Implicit";
            static fn op_Implicit_half5(v: crate::Unity::Mathematics::half) -> crate::Unity::Mathematics::double3 = "op_Implicit";
            static fn op_Implicit_i32_1(v: i32) -> crate::Unity::Mathematics::double3 = "op_Implicit";
            static fn op_Implicit_int3_2(v: crate::Unity::Mathematics::int3) -> crate::Unity::Mathematics::double3 = "op_Implicit";
            static fn op_Implicit_u32_3(v: u32) -> crate::Unity::Mathematics::double3 = "op_Implicit";
            static fn op_Implicit_uint3_4(v: crate::Unity::Mathematics::uint3) -> crate::Unity::Mathematics::double3 = "op_Implicit";
            static fn op_Increment(val: crate::Unity::Mathematics::double3) -> crate::Unity::Mathematics::double3;
            static fn op_Inequality_double3_double3_0(lhs: crate::Unity::Mathematics::double3, rhs: crate::Unity::Mathematics::double3) -> crate::Unity::Mathematics::bool3 = "op_Inequality";
            static fn op_Inequality_double3_f64_1(lhs: crate::Unity::Mathematics::double3, rhs: f64) -> crate::Unity::Mathematics::bool3 = "op_Inequality";
            static fn op_Inequality_f64_double3_2(lhs: f64, rhs: crate::Unity::Mathematics::double3) -> crate::Unity::Mathematics::bool3 = "op_Inequality";
            static fn op_LessThanOrEqual_double3_double3_0(lhs: crate::Unity::Mathematics::double3, rhs: crate::Unity::Mathematics::double3) -> crate::Unity::Mathematics::bool3 = "op_LessThanOrEqual";
            static fn op_LessThanOrEqual_double3_f64_1(lhs: crate::Unity::Mathematics::double3, rhs: f64) -> crate::Unity::Mathematics::bool3 = "op_LessThanOrEqual";
            static fn op_LessThanOrEqual_f64_double3_2(lhs: f64, rhs: crate::Unity::Mathematics::double3) -> crate::Unity::Mathematics::bool3 = "op_LessThanOrEqual";
            static fn op_LessThan_double3_double3_0(lhs: crate::Unity::Mathematics::double3, rhs: crate::Unity::Mathematics::double3) -> crate::Unity::Mathematics::bool3 = "op_LessThan";
            static fn op_LessThan_double3_f64_1(lhs: crate::Unity::Mathematics::double3, rhs: f64) -> crate::Unity::Mathematics::bool3 = "op_LessThan";
            static fn op_LessThan_f64_double3_2(lhs: f64, rhs: crate::Unity::Mathematics::double3) -> crate::Unity::Mathematics::bool3 = "op_LessThan";
            static fn op_Modulus_double3_double3_0(lhs: crate::Unity::Mathematics::double3, rhs: crate::Unity::Mathematics::double3) -> crate::Unity::Mathematics::double3 = "op_Modulus";
            static fn op_Modulus_double3_f64_1(lhs: crate::Unity::Mathematics::double3, rhs: f64) -> crate::Unity::Mathematics::double3 = "op_Modulus";
            static fn op_Modulus_f64_double3_2(lhs: f64, rhs: crate::Unity::Mathematics::double3) -> crate::Unity::Mathematics::double3 = "op_Modulus";
            static fn op_Multiply_double3_double3_0(lhs: crate::Unity::Mathematics::double3, rhs: crate::Unity::Mathematics::double3) -> crate::Unity::Mathematics::double3 = "op_Multiply";
            static fn op_Multiply_double3_f64_1(lhs: crate::Unity::Mathematics::double3, rhs: f64) -> crate::Unity::Mathematics::double3 = "op_Multiply";
            static fn op_Multiply_f64_double3_2(lhs: f64, rhs: crate::Unity::Mathematics::double3) -> crate::Unity::Mathematics::double3 = "op_Multiply";
            static fn op_Subtraction_double3_double3_0(lhs: crate::Unity::Mathematics::double3, rhs: crate::Unity::Mathematics::double3) -> crate::Unity::Mathematics::double3 = "op_Subtraction";
            static fn op_Subtraction_double3_f64_1(lhs: crate::Unity::Mathematics::double3, rhs: f64) -> crate::Unity::Mathematics::double3 = "op_Subtraction";
            static fn op_Subtraction_f64_double3_2(lhs: f64, rhs: crate::Unity::Mathematics::double3) -> crate::Unity::Mathematics::double3 = "op_Subtraction";
            static fn op_UnaryNegation(val: crate::Unity::Mathematics::double3) -> crate::Unity::Mathematics::double3;
            static fn op_UnaryPlus(val: crate::Unity::Mathematics::double3) -> crate::Unity::Mathematics::double3;
            inst fn set_Item(index: i32, value: f64);
            inst fn set_xy(value: crate::Unity::Mathematics::double2);
            inst fn set_xyz(value: crate::Unity::Mathematics::double3);
            inst fn set_xz(value: crate::Unity::Mathematics::double2);
            inst fn set_xzy(value: crate::Unity::Mathematics::double3);
            inst fn set_yx(value: crate::Unity::Mathematics::double2);
            inst fn set_yxz(value: crate::Unity::Mathematics::double3);
            inst fn set_yz(value: crate::Unity::Mathematics::double2);
            inst fn set_yzx(value: crate::Unity::Mathematics::double3);
            inst fn set_zx(value: crate::Unity::Mathematics::double2);
            inst fn set_zxy(value: crate::Unity::Mathematics::double3);
            inst fn set_zy(value: crate::Unity::Mathematics::double2);
            inst fn set_zyx(value: crate::Unity::Mathematics::double3);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Mathematics+double3+DebuggerProxy")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "double3/DebuggerProxy", feature = "Unity+Mathematics+double3+DebuggerProxy")]
    class double3_DebuggerProxy: __il::Il2CppObject {
        fields {
            pub x: f64,
            pub y: f64,
            pub z: f64,
        }
        methods {
            ctor fn New(v: crate::Unity::Mathematics::double3);
            inst fn _ctor(v: crate::Unity::Mathematics::double3) = ".ctor";
        }
    }
}

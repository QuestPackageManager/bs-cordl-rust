use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Mathematics+int3")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "int3", feature = "Unity+Mathematics+int3")]
    struct int3 {
        implements {
            crate::System::IEquatable_1<crate::Unity::Mathematics::int3>,
            crate::System::IFormattable,
        }
        fields {
            pub x: i32,
            pub y: i32,
            pub z: i32,
        }
        types {
            #[cfg(feature = "Unity+Mathematics+int3+DebuggerProxy")]
            pub DebuggerProxy = crate::Unity::Mathematics::int3_DebuggerProxy;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(o: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_int3_0(rhs: crate::Unity::Mathematics::int3) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider1(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor__cordl_bool5(v: bool) = ".ctor";
            inst fn _ctor_bool3_6(v: crate::Unity::Mathematics::bool3) = ".ctor";
            inst fn _ctor_double3_12(v: crate::Unity::Mathematics::double3) = ".ctor";
            inst fn _ctor_f32_9(v: f32) = ".ctor";
            inst fn _ctor_f64_11(v: f64) = ".ctor";
            inst fn _ctor_float3_10(v: crate::Unity::Mathematics::float3) = ".ctor";
            inst fn _ctor_i32_4(v: i32) = ".ctor";
            inst fn _ctor_i32_i32_i32_0(x: i32, y: i32, z: i32) = ".ctor";
            inst fn _ctor_i32_int2_1(x: i32, yz: crate::Unity::Mathematics::int2) = ".ctor";
            inst fn _ctor_int2_i32_2(xy: crate::Unity::Mathematics::int2, z: i32) = ".ctor";
            inst fn _ctor_int3_3(xyz: crate::Unity::Mathematics::int3) = ".ctor";
            inst fn _ctor_u32_7(v: u32) = ".ctor";
            inst fn _ctor_uint3_8(v: crate::Unity::Mathematics::uint3) = ".ctor";
            inst fn get_Item(index: i32) -> i32;
            inst fn get_xx() -> crate::Unity::Mathematics::int2;
            inst fn get_xxx() -> crate::Unity::Mathematics::int3;
            inst fn get_xxxx() -> crate::Unity::Mathematics::int4;
            inst fn get_xxxy() -> crate::Unity::Mathematics::int4;
            inst fn get_xxxz() -> crate::Unity::Mathematics::int4;
            inst fn get_xxy() -> crate::Unity::Mathematics::int3;
            inst fn get_xxyx() -> crate::Unity::Mathematics::int4;
            inst fn get_xxyy() -> crate::Unity::Mathematics::int4;
            inst fn get_xxyz() -> crate::Unity::Mathematics::int4;
            inst fn get_xxz() -> crate::Unity::Mathematics::int3;
            inst fn get_xxzx() -> crate::Unity::Mathematics::int4;
            inst fn get_xxzy() -> crate::Unity::Mathematics::int4;
            inst fn get_xxzz() -> crate::Unity::Mathematics::int4;
            inst fn get_xy() -> crate::Unity::Mathematics::int2;
            inst fn get_xyx() -> crate::Unity::Mathematics::int3;
            inst fn get_xyxx() -> crate::Unity::Mathematics::int4;
            inst fn get_xyxy() -> crate::Unity::Mathematics::int4;
            inst fn get_xyxz() -> crate::Unity::Mathematics::int4;
            inst fn get_xyy() -> crate::Unity::Mathematics::int3;
            inst fn get_xyyx() -> crate::Unity::Mathematics::int4;
            inst fn get_xyyy() -> crate::Unity::Mathematics::int4;
            inst fn get_xyyz() -> crate::Unity::Mathematics::int4;
            inst fn get_xyz() -> crate::Unity::Mathematics::int3;
            inst fn get_xyzx() -> crate::Unity::Mathematics::int4;
            inst fn get_xyzy() -> crate::Unity::Mathematics::int4;
            inst fn get_xyzz() -> crate::Unity::Mathematics::int4;
            inst fn get_xz() -> crate::Unity::Mathematics::int2;
            inst fn get_xzx() -> crate::Unity::Mathematics::int3;
            inst fn get_xzxx() -> crate::Unity::Mathematics::int4;
            inst fn get_xzxy() -> crate::Unity::Mathematics::int4;
            inst fn get_xzxz() -> crate::Unity::Mathematics::int4;
            inst fn get_xzy() -> crate::Unity::Mathematics::int3;
            inst fn get_xzyx() -> crate::Unity::Mathematics::int4;
            inst fn get_xzyy() -> crate::Unity::Mathematics::int4;
            inst fn get_xzyz() -> crate::Unity::Mathematics::int4;
            inst fn get_xzz() -> crate::Unity::Mathematics::int3;
            inst fn get_xzzx() -> crate::Unity::Mathematics::int4;
            inst fn get_xzzy() -> crate::Unity::Mathematics::int4;
            inst fn get_xzzz() -> crate::Unity::Mathematics::int4;
            inst fn get_yx() -> crate::Unity::Mathematics::int2;
            inst fn get_yxx() -> crate::Unity::Mathematics::int3;
            inst fn get_yxxx() -> crate::Unity::Mathematics::int4;
            inst fn get_yxxy() -> crate::Unity::Mathematics::int4;
            inst fn get_yxxz() -> crate::Unity::Mathematics::int4;
            inst fn get_yxy() -> crate::Unity::Mathematics::int3;
            inst fn get_yxyx() -> crate::Unity::Mathematics::int4;
            inst fn get_yxyy() -> crate::Unity::Mathematics::int4;
            inst fn get_yxyz() -> crate::Unity::Mathematics::int4;
            inst fn get_yxz() -> crate::Unity::Mathematics::int3;
            inst fn get_yxzx() -> crate::Unity::Mathematics::int4;
            inst fn get_yxzy() -> crate::Unity::Mathematics::int4;
            inst fn get_yxzz() -> crate::Unity::Mathematics::int4;
            inst fn get_yy() -> crate::Unity::Mathematics::int2;
            inst fn get_yyx() -> crate::Unity::Mathematics::int3;
            inst fn get_yyxx() -> crate::Unity::Mathematics::int4;
            inst fn get_yyxy() -> crate::Unity::Mathematics::int4;
            inst fn get_yyxz() -> crate::Unity::Mathematics::int4;
            inst fn get_yyy() -> crate::Unity::Mathematics::int3;
            inst fn get_yyyx() -> crate::Unity::Mathematics::int4;
            inst fn get_yyyy() -> crate::Unity::Mathematics::int4;
            inst fn get_yyyz() -> crate::Unity::Mathematics::int4;
            inst fn get_yyz() -> crate::Unity::Mathematics::int3;
            inst fn get_yyzx() -> crate::Unity::Mathematics::int4;
            inst fn get_yyzy() -> crate::Unity::Mathematics::int4;
            inst fn get_yyzz() -> crate::Unity::Mathematics::int4;
            inst fn get_yz() -> crate::Unity::Mathematics::int2;
            inst fn get_yzx() -> crate::Unity::Mathematics::int3;
            inst fn get_yzxx() -> crate::Unity::Mathematics::int4;
            inst fn get_yzxy() -> crate::Unity::Mathematics::int4;
            inst fn get_yzxz() -> crate::Unity::Mathematics::int4;
            inst fn get_yzy() -> crate::Unity::Mathematics::int3;
            inst fn get_yzyx() -> crate::Unity::Mathematics::int4;
            inst fn get_yzyy() -> crate::Unity::Mathematics::int4;
            inst fn get_yzyz() -> crate::Unity::Mathematics::int4;
            inst fn get_yzz() -> crate::Unity::Mathematics::int3;
            inst fn get_yzzx() -> crate::Unity::Mathematics::int4;
            inst fn get_yzzy() -> crate::Unity::Mathematics::int4;
            inst fn get_yzzz() -> crate::Unity::Mathematics::int4;
            inst fn get_zx() -> crate::Unity::Mathematics::int2;
            inst fn get_zxx() -> crate::Unity::Mathematics::int3;
            inst fn get_zxxx() -> crate::Unity::Mathematics::int4;
            inst fn get_zxxy() -> crate::Unity::Mathematics::int4;
            inst fn get_zxxz() -> crate::Unity::Mathematics::int4;
            inst fn get_zxy() -> crate::Unity::Mathematics::int3;
            inst fn get_zxyx() -> crate::Unity::Mathematics::int4;
            inst fn get_zxyy() -> crate::Unity::Mathematics::int4;
            inst fn get_zxyz() -> crate::Unity::Mathematics::int4;
            inst fn get_zxz() -> crate::Unity::Mathematics::int3;
            inst fn get_zxzx() -> crate::Unity::Mathematics::int4;
            inst fn get_zxzy() -> crate::Unity::Mathematics::int4;
            inst fn get_zxzz() -> crate::Unity::Mathematics::int4;
            inst fn get_zy() -> crate::Unity::Mathematics::int2;
            inst fn get_zyx() -> crate::Unity::Mathematics::int3;
            inst fn get_zyxx() -> crate::Unity::Mathematics::int4;
            inst fn get_zyxy() -> crate::Unity::Mathematics::int4;
            inst fn get_zyxz() -> crate::Unity::Mathematics::int4;
            inst fn get_zyy() -> crate::Unity::Mathematics::int3;
            inst fn get_zyyx() -> crate::Unity::Mathematics::int4;
            inst fn get_zyyy() -> crate::Unity::Mathematics::int4;
            inst fn get_zyyz() -> crate::Unity::Mathematics::int4;
            inst fn get_zyz() -> crate::Unity::Mathematics::int3;
            inst fn get_zyzx() -> crate::Unity::Mathematics::int4;
            inst fn get_zyzy() -> crate::Unity::Mathematics::int4;
            inst fn get_zyzz() -> crate::Unity::Mathematics::int4;
            inst fn get_zz() -> crate::Unity::Mathematics::int2;
            inst fn get_zzx() -> crate::Unity::Mathematics::int3;
            inst fn get_zzxx() -> crate::Unity::Mathematics::int4;
            inst fn get_zzxy() -> crate::Unity::Mathematics::int4;
            inst fn get_zzxz() -> crate::Unity::Mathematics::int4;
            inst fn get_zzy() -> crate::Unity::Mathematics::int3;
            inst fn get_zzyx() -> crate::Unity::Mathematics::int4;
            inst fn get_zzyy() -> crate::Unity::Mathematics::int4;
            inst fn get_zzyz() -> crate::Unity::Mathematics::int4;
            inst fn get_zzz() -> crate::Unity::Mathematics::int3;
            inst fn get_zzzx() -> crate::Unity::Mathematics::int4;
            inst fn get_zzzy() -> crate::Unity::Mathematics::int4;
            inst fn get_zzzz() -> crate::Unity::Mathematics::int4;
            static fn op_Addition_i32_int3_2(lhs: i32, rhs: crate::Unity::Mathematics::int3) -> crate::Unity::Mathematics::int3 = "op_Addition";
            static fn op_Addition_int3_i32_1(lhs: crate::Unity::Mathematics::int3, rhs: i32) -> crate::Unity::Mathematics::int3 = "op_Addition";
            static fn op_Addition_int3_int3_0(lhs: crate::Unity::Mathematics::int3, rhs: crate::Unity::Mathematics::int3) -> crate::Unity::Mathematics::int3 = "op_Addition";
            static fn op_BitwiseAnd_i32_int3_2(lhs: i32, rhs: crate::Unity::Mathematics::int3) -> crate::Unity::Mathematics::int3 = "op_BitwiseAnd";
            static fn op_BitwiseAnd_int3_i32_1(lhs: crate::Unity::Mathematics::int3, rhs: i32) -> crate::Unity::Mathematics::int3 = "op_BitwiseAnd";
            static fn op_BitwiseAnd_int3_int3_0(lhs: crate::Unity::Mathematics::int3, rhs: crate::Unity::Mathematics::int3) -> crate::Unity::Mathematics::int3 = "op_BitwiseAnd";
            static fn op_BitwiseOr_i32_int3_2(lhs: i32, rhs: crate::Unity::Mathematics::int3) -> crate::Unity::Mathematics::int3 = "op_BitwiseOr";
            static fn op_BitwiseOr_int3_i32_1(lhs: crate::Unity::Mathematics::int3, rhs: i32) -> crate::Unity::Mathematics::int3 = "op_BitwiseOr";
            static fn op_BitwiseOr_int3_int3_0(lhs: crate::Unity::Mathematics::int3, rhs: crate::Unity::Mathematics::int3) -> crate::Unity::Mathematics::int3 = "op_BitwiseOr";
            static fn op_Decrement(val: crate::Unity::Mathematics::int3) -> crate::Unity::Mathematics::int3;
            static fn op_Division_i32_int3_2(lhs: i32, rhs: crate::Unity::Mathematics::int3) -> crate::Unity::Mathematics::int3 = "op_Division";
            static fn op_Division_int3_i32_1(lhs: crate::Unity::Mathematics::int3, rhs: i32) -> crate::Unity::Mathematics::int3 = "op_Division";
            static fn op_Division_int3_int3_0(lhs: crate::Unity::Mathematics::int3, rhs: crate::Unity::Mathematics::int3) -> crate::Unity::Mathematics::int3 = "op_Division";
            static fn op_Equality_i32_int3_2(lhs: i32, rhs: crate::Unity::Mathematics::int3) -> crate::Unity::Mathematics::bool3 = "op_Equality";
            static fn op_Equality_int3_i32_1(lhs: crate::Unity::Mathematics::int3, rhs: i32) -> crate::Unity::Mathematics::bool3 = "op_Equality";
            static fn op_Equality_int3_int3_0(lhs: crate::Unity::Mathematics::int3, rhs: crate::Unity::Mathematics::int3) -> crate::Unity::Mathematics::bool3 = "op_Equality";
            static fn op_ExclusiveOr_i32_int3_2(lhs: i32, rhs: crate::Unity::Mathematics::int3) -> crate::Unity::Mathematics::int3 = "op_ExclusiveOr";
            static fn op_ExclusiveOr_int3_i32_1(lhs: crate::Unity::Mathematics::int3, rhs: i32) -> crate::Unity::Mathematics::int3 = "op_ExclusiveOr";
            static fn op_ExclusiveOr_int3_int3_0(lhs: crate::Unity::Mathematics::int3, rhs: crate::Unity::Mathematics::int3) -> crate::Unity::Mathematics::int3 = "op_ExclusiveOr";
            static fn op_Explicit__cordl_bool0(v: bool) -> crate::Unity::Mathematics::int3 = "op_Explicit";
            static fn op_Explicit_bool3_1(v: crate::Unity::Mathematics::bool3) -> crate::Unity::Mathematics::int3 = "op_Explicit";
            static fn op_Explicit_double3_7(v: crate::Unity::Mathematics::double3) -> crate::Unity::Mathematics::int3 = "op_Explicit";
            static fn op_Explicit_f32_4(v: f32) -> crate::Unity::Mathematics::int3 = "op_Explicit";
            static fn op_Explicit_f64_6(v: f64) -> crate::Unity::Mathematics::int3 = "op_Explicit";
            static fn op_Explicit_float3_5(v: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::int3 = "op_Explicit";
            static fn op_Explicit_u32_2(v: u32) -> crate::Unity::Mathematics::int3 = "op_Explicit";
            static fn op_Explicit_uint3_3(v: crate::Unity::Mathematics::uint3) -> crate::Unity::Mathematics::int3 = "op_Explicit";
            static fn op_GreaterThanOrEqual_i32_int3_2(lhs: i32, rhs: crate::Unity::Mathematics::int3) -> crate::Unity::Mathematics::bool3 = "op_GreaterThanOrEqual";
            static fn op_GreaterThanOrEqual_int3_i32_1(lhs: crate::Unity::Mathematics::int3, rhs: i32) -> crate::Unity::Mathematics::bool3 = "op_GreaterThanOrEqual";
            static fn op_GreaterThanOrEqual_int3_int3_0(lhs: crate::Unity::Mathematics::int3, rhs: crate::Unity::Mathematics::int3) -> crate::Unity::Mathematics::bool3 = "op_GreaterThanOrEqual";
            static fn op_GreaterThan_i32_int3_2(lhs: i32, rhs: crate::Unity::Mathematics::int3) -> crate::Unity::Mathematics::bool3 = "op_GreaterThan";
            static fn op_GreaterThan_int3_i32_1(lhs: crate::Unity::Mathematics::int3, rhs: i32) -> crate::Unity::Mathematics::bool3 = "op_GreaterThan";
            static fn op_GreaterThan_int3_int3_0(lhs: crate::Unity::Mathematics::int3, rhs: crate::Unity::Mathematics::int3) -> crate::Unity::Mathematics::bool3 = "op_GreaterThan";
            static fn op_Implicit(v: i32) -> crate::Unity::Mathematics::int3;
            static fn op_Increment(val: crate::Unity::Mathematics::int3) -> crate::Unity::Mathematics::int3;
            static fn op_Inequality_i32_int3_2(lhs: i32, rhs: crate::Unity::Mathematics::int3) -> crate::Unity::Mathematics::bool3 = "op_Inequality";
            static fn op_Inequality_int3_i32_1(lhs: crate::Unity::Mathematics::int3, rhs: i32) -> crate::Unity::Mathematics::bool3 = "op_Inequality";
            static fn op_Inequality_int3_int3_0(lhs: crate::Unity::Mathematics::int3, rhs: crate::Unity::Mathematics::int3) -> crate::Unity::Mathematics::bool3 = "op_Inequality";
            static fn op_LeftShift(x: crate::Unity::Mathematics::int3, n: i32) -> crate::Unity::Mathematics::int3;
            static fn op_LessThanOrEqual_i32_int3_2(lhs: i32, rhs: crate::Unity::Mathematics::int3) -> crate::Unity::Mathematics::bool3 = "op_LessThanOrEqual";
            static fn op_LessThanOrEqual_int3_i32_1(lhs: crate::Unity::Mathematics::int3, rhs: i32) -> crate::Unity::Mathematics::bool3 = "op_LessThanOrEqual";
            static fn op_LessThanOrEqual_int3_int3_0(lhs: crate::Unity::Mathematics::int3, rhs: crate::Unity::Mathematics::int3) -> crate::Unity::Mathematics::bool3 = "op_LessThanOrEqual";
            static fn op_LessThan_i32_int3_2(lhs: i32, rhs: crate::Unity::Mathematics::int3) -> crate::Unity::Mathematics::bool3 = "op_LessThan";
            static fn op_LessThan_int3_i32_1(lhs: crate::Unity::Mathematics::int3, rhs: i32) -> crate::Unity::Mathematics::bool3 = "op_LessThan";
            static fn op_LessThan_int3_int3_0(lhs: crate::Unity::Mathematics::int3, rhs: crate::Unity::Mathematics::int3) -> crate::Unity::Mathematics::bool3 = "op_LessThan";
            static fn op_Modulus_i32_int3_2(lhs: i32, rhs: crate::Unity::Mathematics::int3) -> crate::Unity::Mathematics::int3 = "op_Modulus";
            static fn op_Modulus_int3_i32_1(lhs: crate::Unity::Mathematics::int3, rhs: i32) -> crate::Unity::Mathematics::int3 = "op_Modulus";
            static fn op_Modulus_int3_int3_0(lhs: crate::Unity::Mathematics::int3, rhs: crate::Unity::Mathematics::int3) -> crate::Unity::Mathematics::int3 = "op_Modulus";
            static fn op_Multiply_i32_int3_2(lhs: i32, rhs: crate::Unity::Mathematics::int3) -> crate::Unity::Mathematics::int3 = "op_Multiply";
            static fn op_Multiply_int3_i32_1(lhs: crate::Unity::Mathematics::int3, rhs: i32) -> crate::Unity::Mathematics::int3 = "op_Multiply";
            static fn op_Multiply_int3_int3_0(lhs: crate::Unity::Mathematics::int3, rhs: crate::Unity::Mathematics::int3) -> crate::Unity::Mathematics::int3 = "op_Multiply";
            static fn op_OnesComplement(val: crate::Unity::Mathematics::int3) -> crate::Unity::Mathematics::int3;
            static fn op_RightShift(x: crate::Unity::Mathematics::int3, n: i32) -> crate::Unity::Mathematics::int3;
            static fn op_Subtraction_i32_int3_2(lhs: i32, rhs: crate::Unity::Mathematics::int3) -> crate::Unity::Mathematics::int3 = "op_Subtraction";
            static fn op_Subtraction_int3_i32_1(lhs: crate::Unity::Mathematics::int3, rhs: i32) -> crate::Unity::Mathematics::int3 = "op_Subtraction";
            static fn op_Subtraction_int3_int3_0(lhs: crate::Unity::Mathematics::int3, rhs: crate::Unity::Mathematics::int3) -> crate::Unity::Mathematics::int3 = "op_Subtraction";
            static fn op_UnaryNegation(val: crate::Unity::Mathematics::int3) -> crate::Unity::Mathematics::int3;
            static fn op_UnaryPlus(val: crate::Unity::Mathematics::int3) -> crate::Unity::Mathematics::int3;
            inst fn set_Item(index: i32, value: i32);
            inst fn set_xy(value: crate::Unity::Mathematics::int2);
            inst fn set_xyz(value: crate::Unity::Mathematics::int3);
            inst fn set_xz(value: crate::Unity::Mathematics::int2);
            inst fn set_xzy(value: crate::Unity::Mathematics::int3);
            inst fn set_yx(value: crate::Unity::Mathematics::int2);
            inst fn set_yxz(value: crate::Unity::Mathematics::int3);
            inst fn set_yz(value: crate::Unity::Mathematics::int2);
            inst fn set_yzx(value: crate::Unity::Mathematics::int3);
            inst fn set_zx(value: crate::Unity::Mathematics::int2);
            inst fn set_zxy(value: crate::Unity::Mathematics::int3);
            inst fn set_zy(value: crate::Unity::Mathematics::int2);
            inst fn set_zyx(value: crate::Unity::Mathematics::int3);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Mathematics+int3+DebuggerProxy")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "int3/DebuggerProxy", feature = "Unity+Mathematics+int3+DebuggerProxy")]
    class int3_DebuggerProxy: __il::Il2CppObject {
        fields {
            pub x: i32,
            pub y: i32,
            pub z: i32,
        }
        methods {
            ctor fn New(v: crate::Unity::Mathematics::int3);
            inst fn _ctor(v: crate::Unity::Mathematics::int3) = ".ctor";
        }
    }
}

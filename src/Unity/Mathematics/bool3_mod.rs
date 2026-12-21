use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Mathematics+bool3")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "bool3", feature = "Unity+Mathematics+bool3")]
    struct bool3 {
        implements {
            crate::System::IEquatable_1<crate::Unity::Mathematics::bool3>,
        }
        fields {
            pub x: bool,
            pub y: bool,
            pub z: bool,
        }
        types {
            #[cfg(feature = "Unity+Mathematics+bool3+DebuggerProxy")]
            pub DebuggerProxy = crate::Unity::Mathematics::bool3_DebuggerProxy;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(o: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_bool3_0(rhs: crate::Unity::Mathematics::bool3) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor__cordl_bool4(v: bool) = ".ctor";
            inst fn _ctor__cordl_bool__cordl_bool__cordl_bool0(x: bool, y: bool, z: bool) = ".ctor";
            inst fn _ctor__cordl_bool_bool2_1(x: bool, yz: crate::Unity::Mathematics::bool2) = ".ctor";
            inst fn _ctor_bool2__cordl_bool2(xy: crate::Unity::Mathematics::bool2, z: bool) = ".ctor";
            inst fn _ctor_bool3_3(xyz: crate::Unity::Mathematics::bool3) = ".ctor";
            inst fn get_Item(index: i32) -> bool;
            inst fn get_xx() -> crate::Unity::Mathematics::bool2;
            inst fn get_xxx() -> crate::Unity::Mathematics::bool3;
            inst fn get_xxxx() -> crate::Unity::Mathematics::bool4;
            inst fn get_xxxy() -> crate::Unity::Mathematics::bool4;
            inst fn get_xxxz() -> crate::Unity::Mathematics::bool4;
            inst fn get_xxy() -> crate::Unity::Mathematics::bool3;
            inst fn get_xxyx() -> crate::Unity::Mathematics::bool4;
            inst fn get_xxyy() -> crate::Unity::Mathematics::bool4;
            inst fn get_xxyz() -> crate::Unity::Mathematics::bool4;
            inst fn get_xxz() -> crate::Unity::Mathematics::bool3;
            inst fn get_xxzx() -> crate::Unity::Mathematics::bool4;
            inst fn get_xxzy() -> crate::Unity::Mathematics::bool4;
            inst fn get_xxzz() -> crate::Unity::Mathematics::bool4;
            inst fn get_xy() -> crate::Unity::Mathematics::bool2;
            inst fn get_xyx() -> crate::Unity::Mathematics::bool3;
            inst fn get_xyxx() -> crate::Unity::Mathematics::bool4;
            inst fn get_xyxy() -> crate::Unity::Mathematics::bool4;
            inst fn get_xyxz() -> crate::Unity::Mathematics::bool4;
            inst fn get_xyy() -> crate::Unity::Mathematics::bool3;
            inst fn get_xyyx() -> crate::Unity::Mathematics::bool4;
            inst fn get_xyyy() -> crate::Unity::Mathematics::bool4;
            inst fn get_xyyz() -> crate::Unity::Mathematics::bool4;
            inst fn get_xyz() -> crate::Unity::Mathematics::bool3;
            inst fn get_xyzx() -> crate::Unity::Mathematics::bool4;
            inst fn get_xyzy() -> crate::Unity::Mathematics::bool4;
            inst fn get_xyzz() -> crate::Unity::Mathematics::bool4;
            inst fn get_xz() -> crate::Unity::Mathematics::bool2;
            inst fn get_xzx() -> crate::Unity::Mathematics::bool3;
            inst fn get_xzxx() -> crate::Unity::Mathematics::bool4;
            inst fn get_xzxy() -> crate::Unity::Mathematics::bool4;
            inst fn get_xzxz() -> crate::Unity::Mathematics::bool4;
            inst fn get_xzy() -> crate::Unity::Mathematics::bool3;
            inst fn get_xzyx() -> crate::Unity::Mathematics::bool4;
            inst fn get_xzyy() -> crate::Unity::Mathematics::bool4;
            inst fn get_xzyz() -> crate::Unity::Mathematics::bool4;
            inst fn get_xzz() -> crate::Unity::Mathematics::bool3;
            inst fn get_xzzx() -> crate::Unity::Mathematics::bool4;
            inst fn get_xzzy() -> crate::Unity::Mathematics::bool4;
            inst fn get_xzzz() -> crate::Unity::Mathematics::bool4;
            inst fn get_yx() -> crate::Unity::Mathematics::bool2;
            inst fn get_yxx() -> crate::Unity::Mathematics::bool3;
            inst fn get_yxxx() -> crate::Unity::Mathematics::bool4;
            inst fn get_yxxy() -> crate::Unity::Mathematics::bool4;
            inst fn get_yxxz() -> crate::Unity::Mathematics::bool4;
            inst fn get_yxy() -> crate::Unity::Mathematics::bool3;
            inst fn get_yxyx() -> crate::Unity::Mathematics::bool4;
            inst fn get_yxyy() -> crate::Unity::Mathematics::bool4;
            inst fn get_yxyz() -> crate::Unity::Mathematics::bool4;
            inst fn get_yxz() -> crate::Unity::Mathematics::bool3;
            inst fn get_yxzx() -> crate::Unity::Mathematics::bool4;
            inst fn get_yxzy() -> crate::Unity::Mathematics::bool4;
            inst fn get_yxzz() -> crate::Unity::Mathematics::bool4;
            inst fn get_yy() -> crate::Unity::Mathematics::bool2;
            inst fn get_yyx() -> crate::Unity::Mathematics::bool3;
            inst fn get_yyxx() -> crate::Unity::Mathematics::bool4;
            inst fn get_yyxy() -> crate::Unity::Mathematics::bool4;
            inst fn get_yyxz() -> crate::Unity::Mathematics::bool4;
            inst fn get_yyy() -> crate::Unity::Mathematics::bool3;
            inst fn get_yyyx() -> crate::Unity::Mathematics::bool4;
            inst fn get_yyyy() -> crate::Unity::Mathematics::bool4;
            inst fn get_yyyz() -> crate::Unity::Mathematics::bool4;
            inst fn get_yyz() -> crate::Unity::Mathematics::bool3;
            inst fn get_yyzx() -> crate::Unity::Mathematics::bool4;
            inst fn get_yyzy() -> crate::Unity::Mathematics::bool4;
            inst fn get_yyzz() -> crate::Unity::Mathematics::bool4;
            inst fn get_yz() -> crate::Unity::Mathematics::bool2;
            inst fn get_yzx() -> crate::Unity::Mathematics::bool3;
            inst fn get_yzxx() -> crate::Unity::Mathematics::bool4;
            inst fn get_yzxy() -> crate::Unity::Mathematics::bool4;
            inst fn get_yzxz() -> crate::Unity::Mathematics::bool4;
            inst fn get_yzy() -> crate::Unity::Mathematics::bool3;
            inst fn get_yzyx() -> crate::Unity::Mathematics::bool4;
            inst fn get_yzyy() -> crate::Unity::Mathematics::bool4;
            inst fn get_yzyz() -> crate::Unity::Mathematics::bool4;
            inst fn get_yzz() -> crate::Unity::Mathematics::bool3;
            inst fn get_yzzx() -> crate::Unity::Mathematics::bool4;
            inst fn get_yzzy() -> crate::Unity::Mathematics::bool4;
            inst fn get_yzzz() -> crate::Unity::Mathematics::bool4;
            inst fn get_zx() -> crate::Unity::Mathematics::bool2;
            inst fn get_zxx() -> crate::Unity::Mathematics::bool3;
            inst fn get_zxxx() -> crate::Unity::Mathematics::bool4;
            inst fn get_zxxy() -> crate::Unity::Mathematics::bool4;
            inst fn get_zxxz() -> crate::Unity::Mathematics::bool4;
            inst fn get_zxy() -> crate::Unity::Mathematics::bool3;
            inst fn get_zxyx() -> crate::Unity::Mathematics::bool4;
            inst fn get_zxyy() -> crate::Unity::Mathematics::bool4;
            inst fn get_zxyz() -> crate::Unity::Mathematics::bool4;
            inst fn get_zxz() -> crate::Unity::Mathematics::bool3;
            inst fn get_zxzx() -> crate::Unity::Mathematics::bool4;
            inst fn get_zxzy() -> crate::Unity::Mathematics::bool4;
            inst fn get_zxzz() -> crate::Unity::Mathematics::bool4;
            inst fn get_zy() -> crate::Unity::Mathematics::bool2;
            inst fn get_zyx() -> crate::Unity::Mathematics::bool3;
            inst fn get_zyxx() -> crate::Unity::Mathematics::bool4;
            inst fn get_zyxy() -> crate::Unity::Mathematics::bool4;
            inst fn get_zyxz() -> crate::Unity::Mathematics::bool4;
            inst fn get_zyy() -> crate::Unity::Mathematics::bool3;
            inst fn get_zyyx() -> crate::Unity::Mathematics::bool4;
            inst fn get_zyyy() -> crate::Unity::Mathematics::bool4;
            inst fn get_zyyz() -> crate::Unity::Mathematics::bool4;
            inst fn get_zyz() -> crate::Unity::Mathematics::bool3;
            inst fn get_zyzx() -> crate::Unity::Mathematics::bool4;
            inst fn get_zyzy() -> crate::Unity::Mathematics::bool4;
            inst fn get_zyzz() -> crate::Unity::Mathematics::bool4;
            inst fn get_zz() -> crate::Unity::Mathematics::bool2;
            inst fn get_zzx() -> crate::Unity::Mathematics::bool3;
            inst fn get_zzxx() -> crate::Unity::Mathematics::bool4;
            inst fn get_zzxy() -> crate::Unity::Mathematics::bool4;
            inst fn get_zzxz() -> crate::Unity::Mathematics::bool4;
            inst fn get_zzy() -> crate::Unity::Mathematics::bool3;
            inst fn get_zzyx() -> crate::Unity::Mathematics::bool4;
            inst fn get_zzyy() -> crate::Unity::Mathematics::bool4;
            inst fn get_zzyz() -> crate::Unity::Mathematics::bool4;
            inst fn get_zzz() -> crate::Unity::Mathematics::bool3;
            inst fn get_zzzx() -> crate::Unity::Mathematics::bool4;
            inst fn get_zzzy() -> crate::Unity::Mathematics::bool4;
            inst fn get_zzzz() -> crate::Unity::Mathematics::bool4;
            static fn op_BitwiseAnd__cordl_bool_bool3_2(lhs: bool, rhs: crate::Unity::Mathematics::bool3) -> crate::Unity::Mathematics::bool3 = "op_BitwiseAnd";
            static fn op_BitwiseAnd_bool3__cordl_bool1(lhs: crate::Unity::Mathematics::bool3, rhs: bool) -> crate::Unity::Mathematics::bool3 = "op_BitwiseAnd";
            static fn op_BitwiseAnd_bool3_bool3_0(lhs: crate::Unity::Mathematics::bool3, rhs: crate::Unity::Mathematics::bool3) -> crate::Unity::Mathematics::bool3 = "op_BitwiseAnd";
            static fn op_BitwiseOr__cordl_bool_bool3_2(lhs: bool, rhs: crate::Unity::Mathematics::bool3) -> crate::Unity::Mathematics::bool3 = "op_BitwiseOr";
            static fn op_BitwiseOr_bool3__cordl_bool1(lhs: crate::Unity::Mathematics::bool3, rhs: bool) -> crate::Unity::Mathematics::bool3 = "op_BitwiseOr";
            static fn op_BitwiseOr_bool3_bool3_0(lhs: crate::Unity::Mathematics::bool3, rhs: crate::Unity::Mathematics::bool3) -> crate::Unity::Mathematics::bool3 = "op_BitwiseOr";
            static fn op_Equality__cordl_bool_bool3_2(lhs: bool, rhs: crate::Unity::Mathematics::bool3) -> crate::Unity::Mathematics::bool3 = "op_Equality";
            static fn op_Equality_bool3__cordl_bool1(lhs: crate::Unity::Mathematics::bool3, rhs: bool) -> crate::Unity::Mathematics::bool3 = "op_Equality";
            static fn op_Equality_bool3_bool3_0(lhs: crate::Unity::Mathematics::bool3, rhs: crate::Unity::Mathematics::bool3) -> crate::Unity::Mathematics::bool3 = "op_Equality";
            static fn op_ExclusiveOr__cordl_bool_bool3_2(lhs: bool, rhs: crate::Unity::Mathematics::bool3) -> crate::Unity::Mathematics::bool3 = "op_ExclusiveOr";
            static fn op_ExclusiveOr_bool3__cordl_bool1(lhs: crate::Unity::Mathematics::bool3, rhs: bool) -> crate::Unity::Mathematics::bool3 = "op_ExclusiveOr";
            static fn op_ExclusiveOr_bool3_bool3_0(lhs: crate::Unity::Mathematics::bool3, rhs: crate::Unity::Mathematics::bool3) -> crate::Unity::Mathematics::bool3 = "op_ExclusiveOr";
            static fn op_Implicit(v: bool) -> crate::Unity::Mathematics::bool3;
            static fn op_Inequality__cordl_bool_bool3_2(lhs: bool, rhs: crate::Unity::Mathematics::bool3) -> crate::Unity::Mathematics::bool3 = "op_Inequality";
            static fn op_Inequality_bool3__cordl_bool1(lhs: crate::Unity::Mathematics::bool3, rhs: bool) -> crate::Unity::Mathematics::bool3 = "op_Inequality";
            static fn op_Inequality_bool3_bool3_0(lhs: crate::Unity::Mathematics::bool3, rhs: crate::Unity::Mathematics::bool3) -> crate::Unity::Mathematics::bool3 = "op_Inequality";
            static fn op_LogicalNot(val: crate::Unity::Mathematics::bool3) -> crate::Unity::Mathematics::bool3;
            inst fn set_Item(index: i32, value: bool);
            inst fn set_xy(value: crate::Unity::Mathematics::bool2);
            inst fn set_xyz(value: crate::Unity::Mathematics::bool3);
            inst fn set_xz(value: crate::Unity::Mathematics::bool2);
            inst fn set_xzy(value: crate::Unity::Mathematics::bool3);
            inst fn set_yx(value: crate::Unity::Mathematics::bool2);
            inst fn set_yxz(value: crate::Unity::Mathematics::bool3);
            inst fn set_yz(value: crate::Unity::Mathematics::bool2);
            inst fn set_yzx(value: crate::Unity::Mathematics::bool3);
            inst fn set_zx(value: crate::Unity::Mathematics::bool2);
            inst fn set_zxy(value: crate::Unity::Mathematics::bool3);
            inst fn set_zy(value: crate::Unity::Mathematics::bool2);
            inst fn set_zyx(value: crate::Unity::Mathematics::bool3);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Mathematics+bool3+DebuggerProxy")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "bool3/DebuggerProxy", feature = "Unity+Mathematics+bool3+DebuggerProxy")]
    class bool3_DebuggerProxy: __il::Il2CppObject {
        fields {
            pub x: bool,
            pub y: bool,
            pub z: bool,
        }
        methods {
            ctor fn New(v: crate::Unity::Mathematics::bool3);
            inst fn _ctor(v: crate::Unity::Mathematics::bool3) = ".ctor";
        }
    }
}

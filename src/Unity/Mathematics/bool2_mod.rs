use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Mathematics+bool2")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "bool2", feature = "Unity+Mathematics+bool2")]
    struct bool2 {
        implements {
            crate::System::IEquatable_1<crate::Unity::Mathematics::bool2>,
        }
        fields {
            pub x: bool,
            pub y: bool,
        }
        types {
            #[cfg(feature = "Unity+Mathematics+bool2+DebuggerProxy")]
            pub DebuggerProxy = crate::Unity::Mathematics::bool2_DebuggerProxy;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(o: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_bool2_0(rhs: crate::Unity::Mathematics::bool2) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor__cordl_bool2(v: bool) = ".ctor";
            inst fn _ctor__cordl_bool__cordl_bool0(x: bool, y: bool) = ".ctor";
            inst fn _ctor_bool2_1(xy: crate::Unity::Mathematics::bool2) = ".ctor";
            inst fn get_Item(index: i32) -> bool;
            inst fn get_xx() -> crate::Unity::Mathematics::bool2;
            inst fn get_xxx() -> crate::Unity::Mathematics::bool3;
            inst fn get_xxxx() -> crate::Unity::Mathematics::bool4;
            inst fn get_xxxy() -> crate::Unity::Mathematics::bool4;
            inst fn get_xxy() -> crate::Unity::Mathematics::bool3;
            inst fn get_xxyx() -> crate::Unity::Mathematics::bool4;
            inst fn get_xxyy() -> crate::Unity::Mathematics::bool4;
            inst fn get_xy() -> crate::Unity::Mathematics::bool2;
            inst fn get_xyx() -> crate::Unity::Mathematics::bool3;
            inst fn get_xyxx() -> crate::Unity::Mathematics::bool4;
            inst fn get_xyxy() -> crate::Unity::Mathematics::bool4;
            inst fn get_xyy() -> crate::Unity::Mathematics::bool3;
            inst fn get_xyyx() -> crate::Unity::Mathematics::bool4;
            inst fn get_xyyy() -> crate::Unity::Mathematics::bool4;
            inst fn get_yx() -> crate::Unity::Mathematics::bool2;
            inst fn get_yxx() -> crate::Unity::Mathematics::bool3;
            inst fn get_yxxx() -> crate::Unity::Mathematics::bool4;
            inst fn get_yxxy() -> crate::Unity::Mathematics::bool4;
            inst fn get_yxy() -> crate::Unity::Mathematics::bool3;
            inst fn get_yxyx() -> crate::Unity::Mathematics::bool4;
            inst fn get_yxyy() -> crate::Unity::Mathematics::bool4;
            inst fn get_yy() -> crate::Unity::Mathematics::bool2;
            inst fn get_yyx() -> crate::Unity::Mathematics::bool3;
            inst fn get_yyxx() -> crate::Unity::Mathematics::bool4;
            inst fn get_yyxy() -> crate::Unity::Mathematics::bool4;
            inst fn get_yyy() -> crate::Unity::Mathematics::bool3;
            inst fn get_yyyx() -> crate::Unity::Mathematics::bool4;
            inst fn get_yyyy() -> crate::Unity::Mathematics::bool4;
            static fn op_BitwiseAnd__cordl_bool_bool2_2(lhs: bool, rhs: crate::Unity::Mathematics::bool2) -> crate::Unity::Mathematics::bool2 = "op_BitwiseAnd";
            static fn op_BitwiseAnd_bool2__cordl_bool1(lhs: crate::Unity::Mathematics::bool2, rhs: bool) -> crate::Unity::Mathematics::bool2 = "op_BitwiseAnd";
            static fn op_BitwiseAnd_bool2_bool2_0(lhs: crate::Unity::Mathematics::bool2, rhs: crate::Unity::Mathematics::bool2) -> crate::Unity::Mathematics::bool2 = "op_BitwiseAnd";
            static fn op_BitwiseOr__cordl_bool_bool2_2(lhs: bool, rhs: crate::Unity::Mathematics::bool2) -> crate::Unity::Mathematics::bool2 = "op_BitwiseOr";
            static fn op_BitwiseOr_bool2__cordl_bool1(lhs: crate::Unity::Mathematics::bool2, rhs: bool) -> crate::Unity::Mathematics::bool2 = "op_BitwiseOr";
            static fn op_BitwiseOr_bool2_bool2_0(lhs: crate::Unity::Mathematics::bool2, rhs: crate::Unity::Mathematics::bool2) -> crate::Unity::Mathematics::bool2 = "op_BitwiseOr";
            static fn op_Equality__cordl_bool_bool2_2(lhs: bool, rhs: crate::Unity::Mathematics::bool2) -> crate::Unity::Mathematics::bool2 = "op_Equality";
            static fn op_Equality_bool2__cordl_bool1(lhs: crate::Unity::Mathematics::bool2, rhs: bool) -> crate::Unity::Mathematics::bool2 = "op_Equality";
            static fn op_Equality_bool2_bool2_0(lhs: crate::Unity::Mathematics::bool2, rhs: crate::Unity::Mathematics::bool2) -> crate::Unity::Mathematics::bool2 = "op_Equality";
            static fn op_ExclusiveOr__cordl_bool_bool2_2(lhs: bool, rhs: crate::Unity::Mathematics::bool2) -> crate::Unity::Mathematics::bool2 = "op_ExclusiveOr";
            static fn op_ExclusiveOr_bool2__cordl_bool1(lhs: crate::Unity::Mathematics::bool2, rhs: bool) -> crate::Unity::Mathematics::bool2 = "op_ExclusiveOr";
            static fn op_ExclusiveOr_bool2_bool2_0(lhs: crate::Unity::Mathematics::bool2, rhs: crate::Unity::Mathematics::bool2) -> crate::Unity::Mathematics::bool2 = "op_ExclusiveOr";
            static fn op_Implicit(v: bool) -> crate::Unity::Mathematics::bool2;
            static fn op_Inequality__cordl_bool_bool2_2(lhs: bool, rhs: crate::Unity::Mathematics::bool2) -> crate::Unity::Mathematics::bool2 = "op_Inequality";
            static fn op_Inequality_bool2__cordl_bool1(lhs: crate::Unity::Mathematics::bool2, rhs: bool) -> crate::Unity::Mathematics::bool2 = "op_Inequality";
            static fn op_Inequality_bool2_bool2_0(lhs: crate::Unity::Mathematics::bool2, rhs: crate::Unity::Mathematics::bool2) -> crate::Unity::Mathematics::bool2 = "op_Inequality";
            static fn op_LogicalNot(val: crate::Unity::Mathematics::bool2) -> crate::Unity::Mathematics::bool2;
            inst fn set_Item(index: i32, value: bool);
            inst fn set_xy(value: crate::Unity::Mathematics::bool2);
            inst fn set_yx(value: crate::Unity::Mathematics::bool2);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Mathematics+bool2+DebuggerProxy")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "bool2/DebuggerProxy", feature = "Unity+Mathematics+bool2+DebuggerProxy")]
    class bool2_DebuggerProxy: __il::Il2CppObject {
        fields {
            pub x: bool,
            pub y: bool,
        }
        methods {
            ctor fn New(v: crate::Unity::Mathematics::bool2);
            inst fn _ctor(v: crate::Unity::Mathematics::bool2) = ".ctor";
        }
    }
}

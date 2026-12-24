use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Mathematics+bool3x2")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "bool3x2", feature = "Unity+Mathematics+bool3x2")]
    struct bool3x2 {
        implements {
            crate::System::IEquatable_1<crate::Unity::Mathematics::bool3x2>,
        }
        fields {
            pub c0: crate::Unity::Mathematics::bool3,
            pub c1: crate::Unity::Mathematics::bool3,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(o: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_bool3x2_0(rhs: crate::Unity::Mathematics::bool3x2) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor__cordl_bool2(v: bool) = ".ctor";
            inst fn _ctor__cordl_bool__cordl_bool__cordl_bool__cordl_bool__cordl_bool__cordl_bool1(m00: bool, m01: bool, m10: bool, m11: bool, m20: bool, m21: bool) = ".ctor";
            inst fn _ctor_bool3_bool3_0(c0: crate::Unity::Mathematics::bool3, c1: crate::Unity::Mathematics::bool3) = ".ctor";
            inst fn get_Item(index: i32) -> crate::Unity::Mathematics::bool3 as __il::ByRefMut<crate::Unity::Mathematics::bool3>;
            static fn op_BitwiseAnd__cordl_bool_bool3x2_2(lhs: bool, rhs: crate::Unity::Mathematics::bool3x2) -> crate::Unity::Mathematics::bool3x2 = "op_BitwiseAnd";
            static fn op_BitwiseAnd_bool3x2__cordl_bool1(lhs: crate::Unity::Mathematics::bool3x2, rhs: bool) -> crate::Unity::Mathematics::bool3x2 = "op_BitwiseAnd";
            static fn op_BitwiseAnd_bool3x2_bool3x2_0(lhs: crate::Unity::Mathematics::bool3x2, rhs: crate::Unity::Mathematics::bool3x2) -> crate::Unity::Mathematics::bool3x2 = "op_BitwiseAnd";
            static fn op_BitwiseOr__cordl_bool_bool3x2_2(lhs: bool, rhs: crate::Unity::Mathematics::bool3x2) -> crate::Unity::Mathematics::bool3x2 = "op_BitwiseOr";
            static fn op_BitwiseOr_bool3x2__cordl_bool1(lhs: crate::Unity::Mathematics::bool3x2, rhs: bool) -> crate::Unity::Mathematics::bool3x2 = "op_BitwiseOr";
            static fn op_BitwiseOr_bool3x2_bool3x2_0(lhs: crate::Unity::Mathematics::bool3x2, rhs: crate::Unity::Mathematics::bool3x2) -> crate::Unity::Mathematics::bool3x2 = "op_BitwiseOr";
            static fn op_Equality__cordl_bool_bool3x2_2(lhs: bool, rhs: crate::Unity::Mathematics::bool3x2) -> crate::Unity::Mathematics::bool3x2 = "op_Equality";
            static fn op_Equality_bool3x2__cordl_bool1(lhs: crate::Unity::Mathematics::bool3x2, rhs: bool) -> crate::Unity::Mathematics::bool3x2 = "op_Equality";
            static fn op_Equality_bool3x2_bool3x2_0(lhs: crate::Unity::Mathematics::bool3x2, rhs: crate::Unity::Mathematics::bool3x2) -> crate::Unity::Mathematics::bool3x2 = "op_Equality";
            static fn op_ExclusiveOr__cordl_bool_bool3x2_2(lhs: bool, rhs: crate::Unity::Mathematics::bool3x2) -> crate::Unity::Mathematics::bool3x2 = "op_ExclusiveOr";
            static fn op_ExclusiveOr_bool3x2__cordl_bool1(lhs: crate::Unity::Mathematics::bool3x2, rhs: bool) -> crate::Unity::Mathematics::bool3x2 = "op_ExclusiveOr";
            static fn op_ExclusiveOr_bool3x2_bool3x2_0(lhs: crate::Unity::Mathematics::bool3x2, rhs: crate::Unity::Mathematics::bool3x2) -> crate::Unity::Mathematics::bool3x2 = "op_ExclusiveOr";
            static fn op_Implicit(v: bool) -> crate::Unity::Mathematics::bool3x2;
            static fn op_Inequality__cordl_bool_bool3x2_2(lhs: bool, rhs: crate::Unity::Mathematics::bool3x2) -> crate::Unity::Mathematics::bool3x2 = "op_Inequality";
            static fn op_Inequality_bool3x2__cordl_bool1(lhs: crate::Unity::Mathematics::bool3x2, rhs: bool) -> crate::Unity::Mathematics::bool3x2 = "op_Inequality";
            static fn op_Inequality_bool3x2_bool3x2_0(lhs: crate::Unity::Mathematics::bool3x2, rhs: crate::Unity::Mathematics::bool3x2) -> crate::Unity::Mathematics::bool3x2 = "op_Inequality";
            static fn op_LogicalNot(val: crate::Unity::Mathematics::bool3x2) -> crate::Unity::Mathematics::bool3x2;
        }
    }
}

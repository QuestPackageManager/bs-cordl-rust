use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Mathematics+bool4x4")]
cordl_type! {
    #[il2cpp("Unity.Mathematics", "bool4x4", feature = "Unity+Mathematics+bool4x4")]
    struct bool4x4 {
        implements {
            crate::System::IEquatable_1<crate::Unity::Mathematics::bool4x4>,
        }
        fields {
            pub c0: crate::Unity::Mathematics::bool4,
            pub c1: crate::Unity::Mathematics::bool4,
            pub c2: crate::Unity::Mathematics::bool4,
            pub c3: crate::Unity::Mathematics::bool4,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(o: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_bool4x4_0(rhs: crate::Unity::Mathematics::bool4x4) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor__cordl_bool2(v: bool) = ".ctor";
            inst fn _ctor__cordl_bool__cordl_bool__cordl_bool__cordl_bool__cordl_bool__cordl_bool__cordl_bool__cordl_bool__cordl_bool__cordl_bool__cordl_bool__cordl_bool__cordl_bool__cordl_bool__cordl_bool__cordl_bool1(m00: bool, m01: bool, m02: bool, m03: bool, m10: bool, m11: bool, m12: bool, m13: bool, m20: bool, m21: bool, m22: bool, m23: bool, m30: bool, m31: bool, m32: bool, m33: bool) = ".ctor";
            inst fn _ctor_bool4_bool4_bool4_bool4_0(c0: crate::Unity::Mathematics::bool4, c1: crate::Unity::Mathematics::bool4, c2: crate::Unity::Mathematics::bool4, c3: crate::Unity::Mathematics::bool4) = ".ctor";
            inst fn get_Item(index: i32) -> crate::Unity::Mathematics::bool4 as __il::ByRefMut<crate::Unity::Mathematics::bool4>;
            static fn op_BitwiseAnd__cordl_bool_bool4x4_2(lhs: bool, rhs: crate::Unity::Mathematics::bool4x4) -> crate::Unity::Mathematics::bool4x4 = "op_BitwiseAnd";
            static fn op_BitwiseAnd_bool4x4__cordl_bool1(lhs: crate::Unity::Mathematics::bool4x4, rhs: bool) -> crate::Unity::Mathematics::bool4x4 = "op_BitwiseAnd";
            static fn op_BitwiseAnd_bool4x4_bool4x4_0(lhs: crate::Unity::Mathematics::bool4x4, rhs: crate::Unity::Mathematics::bool4x4) -> crate::Unity::Mathematics::bool4x4 = "op_BitwiseAnd";
            static fn op_BitwiseOr__cordl_bool_bool4x4_2(lhs: bool, rhs: crate::Unity::Mathematics::bool4x4) -> crate::Unity::Mathematics::bool4x4 = "op_BitwiseOr";
            static fn op_BitwiseOr_bool4x4__cordl_bool1(lhs: crate::Unity::Mathematics::bool4x4, rhs: bool) -> crate::Unity::Mathematics::bool4x4 = "op_BitwiseOr";
            static fn op_BitwiseOr_bool4x4_bool4x4_0(lhs: crate::Unity::Mathematics::bool4x4, rhs: crate::Unity::Mathematics::bool4x4) -> crate::Unity::Mathematics::bool4x4 = "op_BitwiseOr";
            static fn op_Equality__cordl_bool_bool4x4_2(lhs: bool, rhs: crate::Unity::Mathematics::bool4x4) -> crate::Unity::Mathematics::bool4x4 = "op_Equality";
            static fn op_Equality_bool4x4__cordl_bool1(lhs: crate::Unity::Mathematics::bool4x4, rhs: bool) -> crate::Unity::Mathematics::bool4x4 = "op_Equality";
            static fn op_Equality_bool4x4_bool4x4_0(lhs: crate::Unity::Mathematics::bool4x4, rhs: crate::Unity::Mathematics::bool4x4) -> crate::Unity::Mathematics::bool4x4 = "op_Equality";
            static fn op_ExclusiveOr__cordl_bool_bool4x4_2(lhs: bool, rhs: crate::Unity::Mathematics::bool4x4) -> crate::Unity::Mathematics::bool4x4 = "op_ExclusiveOr";
            static fn op_ExclusiveOr_bool4x4__cordl_bool1(lhs: crate::Unity::Mathematics::bool4x4, rhs: bool) -> crate::Unity::Mathematics::bool4x4 = "op_ExclusiveOr";
            static fn op_ExclusiveOr_bool4x4_bool4x4_0(lhs: crate::Unity::Mathematics::bool4x4, rhs: crate::Unity::Mathematics::bool4x4) -> crate::Unity::Mathematics::bool4x4 = "op_ExclusiveOr";
            static fn op_Implicit(v: bool) -> crate::Unity::Mathematics::bool4x4;
            static fn op_Inequality__cordl_bool_bool4x4_2(lhs: bool, rhs: crate::Unity::Mathematics::bool4x4) -> crate::Unity::Mathematics::bool4x4 = "op_Inequality";
            static fn op_Inequality_bool4x4__cordl_bool1(lhs: crate::Unity::Mathematics::bool4x4, rhs: bool) -> crate::Unity::Mathematics::bool4x4 = "op_Inequality";
            static fn op_Inequality_bool4x4_bool4x4_0(lhs: crate::Unity::Mathematics::bool4x4, rhs: crate::Unity::Mathematics::bool4x4) -> crate::Unity::Mathematics::bool4x4 = "op_Inequality";
            static fn op_LogicalNot(val: crate::Unity::Mathematics::bool4x4) -> crate::Unity::Mathematics::bool4x4;
        }
    }
}

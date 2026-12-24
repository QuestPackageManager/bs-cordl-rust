use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyNode")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyNode", feature = "Unity+Hierarchy+HierarchyNode")]
    struct HierarchyNode {
        implements {
            crate::System::IEquatable_1<crate::Unity::Hierarchy::HierarchyNode>,
        }
        fields {
            pub m_Id: i32,
            pub m_Version: i32,
        }
        methods {
            inst fn Equals_HierarchyNode0(other: crate::Unity::Hierarchy::HierarchyNode) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            inst fn get_Id() -> i32;
            static fn get_Null() -> crate::Unity::Hierarchy::HierarchyNode as __il::ByRefMut<crate::Unity::Hierarchy::HierarchyNode>;
            inst fn get_Version() -> i32;
            static fn op_Equality(lhs: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, rhs: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>) -> bool;
            static fn op_Inequality(lhs: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, rhs: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>) -> bool;
        }
    }
}

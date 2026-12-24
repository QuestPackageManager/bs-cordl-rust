use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyNodeType")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyNodeType", feature = "Unity+Hierarchy+HierarchyNodeType")]
    struct HierarchyNodeType {
        implements {
            crate::System::IEquatable_1<crate::Unity::Hierarchy::HierarchyNodeType>,
        }
        fields {
            pub m_Id: i32,
        }
        methods {
            inst fn Equals_HierarchyNodeType0(other: crate::Unity::Hierarchy::HierarchyNodeType) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Id() -> i32;
            static fn get_Null() -> crate::Unity::Hierarchy::HierarchyNodeType as __il::ByRefMut<crate::Unity::Hierarchy::HierarchyNodeType>;
            static fn op_Equality(lhs: __il::ByRef<crate::Unity::Hierarchy::HierarchyNodeType>, rhs: __il::ByRef<crate::Unity::Hierarchy::HierarchyNodeType>) -> bool;
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyPropertyId")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyPropertyId", feature = "Unity+Hierarchy+HierarchyPropertyId")]
    struct HierarchyPropertyId {
        implements {
            crate::System::IEquatable_1<crate::Unity::Hierarchy::HierarchyPropertyId>,
        }
        fields {
            pub m_Id: i32,
        }
        methods {
            inst fn Equals_HierarchyPropertyId0(other: crate::Unity::Hierarchy::HierarchyPropertyId) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            inst fn get_Id() -> i32;
            static fn get_Null() -> crate::Unity::Hierarchy::HierarchyPropertyId as __il::ByRefMut<crate::Unity::Hierarchy::HierarchyPropertyId>;
            static fn op_Equality(lhs: __il::ByRef<crate::Unity::Hierarchy::HierarchyPropertyId>, rhs: __il::ByRef<crate::Unity::Hierarchy::HierarchyPropertyId>) -> bool;
        }
    }
}

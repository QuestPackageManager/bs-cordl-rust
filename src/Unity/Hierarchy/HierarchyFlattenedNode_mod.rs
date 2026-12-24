use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyFlattenedNode")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyFlattenedNode", feature = "Unity+Hierarchy+HierarchyFlattenedNode")]
    struct HierarchyFlattenedNode {
        implements {
            crate::System::IEquatable_1<crate::Unity::Hierarchy::HierarchyFlattenedNode>,
        }
        fields {
            pub m_Node: crate::Unity::Hierarchy::HierarchyNode,
            pub m_Type: crate::Unity::Hierarchy::HierarchyNodeType,
            pub m_Version: i32,
            pub m_ParentOffset: i32,
            pub m_NextSiblingOffset: i32,
            pub m_ChildIndex: i32,
            pub m_ChildrenCount: i32,
            pub m_Depth: i32,
        }
        methods {
            inst fn Equals_HierarchyFlattenedNode0(other: crate::Unity::Hierarchy::HierarchyFlattenedNode) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn GetNodeByRef(hierarchyFlattenedNode: __il::ByRef<crate::Unity::Hierarchy::HierarchyFlattenedNode>) -> crate::Unity::Hierarchy::HierarchyNode as __il::ByRefMut<crate::Unity::Hierarchy::HierarchyNode>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            inst fn get_Depth() -> i32;
            inst fn get_NextSiblingOffset() -> i32;
            inst fn get_Node() -> crate::Unity::Hierarchy::HierarchyNode;
            static fn get_Null() -> crate::Unity::Hierarchy::HierarchyFlattenedNode as __il::ByRefMut<crate::Unity::Hierarchy::HierarchyFlattenedNode>;
            static fn op_Equality(lhs: __il::ByRef<crate::Unity::Hierarchy::HierarchyFlattenedNode>, rhs: __il::ByRef<crate::Unity::Hierarchy::HierarchyFlattenedNode>) -> bool;
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyFlattenedNodeChildren")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyFlattenedNodeChildren", feature = "Unity+Hierarchy+HierarchyFlattenedNodeChildren")]
    struct HierarchyFlattenedNodeChildren {
        fields {
            pub m_HierarchyFlattened: __il::Gc<crate::Unity::Hierarchy::HierarchyFlattened>,
            pub m_Node: crate::Unity::Hierarchy::HierarchyNode,
            pub m_Version: i32,
            pub m_Count: i32,
        }
        types {
            #[cfg(feature = "Unity+Hierarchy+HierarchyFlattenedNodeChildren+Enumerator")]
            pub Enumerator = crate::Unity::Hierarchy::HierarchyFlattenedNodeChildren_Enumerator;
        }
        methods {
            inst fn GetEnumerator() -> crate::Unity::Hierarchy::HierarchyFlattenedNodeChildren_Enumerator;
            inst fn ThrowIfVersionChanged();
            inst fn _ctor(hierarchyFlattened: __il::Gc<crate::Unity::Hierarchy::HierarchyFlattened>, node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyFlattenedNodeChildren+Enumerator")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyFlattenedNodeChildren/Enumerator", feature = "Unity+Hierarchy+HierarchyFlattenedNodeChildren+Enumerator")]
    struct HierarchyFlattenedNodeChildren_Enumerator {
        fields {
            pub m_Enumerable: crate::Unity::Hierarchy::HierarchyFlattenedNodeChildren,
            pub m_HierarchyFlattened: __il::Gc<crate::Unity::Hierarchy::HierarchyFlattened>,
            pub m_Node: crate::Unity::Hierarchy::HierarchyNode,
            pub m_CurrentIndex: i32,
            pub m_ChildrenIndex: i32,
            pub m_ChildrenCount: i32,
        }
        methods {
            inst fn MoveNext() -> bool;
            inst fn _ctor(enumerable: crate::Unity::Hierarchy::HierarchyFlattenedNodeChildren, node: crate::Unity::Hierarchy::HierarchyNode) = ".ctor";
            inst fn get_Current() -> __il::ByRefMut<crate::Unity::Hierarchy::HierarchyNode>;
        }
    }
}

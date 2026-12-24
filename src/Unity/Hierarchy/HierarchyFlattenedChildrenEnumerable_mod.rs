use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyFlattenedChildrenEnumerable")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyFlattenedChildrenEnumerable", feature = "Unity+Hierarchy+HierarchyFlattenedChildrenEnumerable")]
    struct HierarchyFlattenedChildrenEnumerable {
        fields {
            pub m_HierarchyFlattened: __il::Gc<crate::Unity::Hierarchy::HierarchyFlattened>,
            pub m_ParentNode: crate::Unity::Hierarchy::HierarchyFlattenedNode,
            pub m_ParentIndex: i32,
        }
        types {
            #[cfg(feature = "Unity+Hierarchy+HierarchyFlattenedChildrenEnumerable+Enumerator")]
            pub Enumerator = crate::Unity::Hierarchy::HierarchyFlattenedChildrenEnumerable_Enumerator;
        }
        methods {
            inst fn GetEnumerator() -> crate::Unity::Hierarchy::HierarchyFlattenedChildrenEnumerable_Enumerator;
            inst fn _ctor(hierarchyFlattened: __il::Gc<crate::Unity::Hierarchy::HierarchyFlattened>, node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyFlattenedChildrenEnumerable+Enumerator")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyFlattenedChildrenEnumerable/Enumerator", feature = "Unity+Hierarchy+HierarchyFlattenedChildrenEnumerable+Enumerator")]
    struct HierarchyFlattenedChildrenEnumerable_Enumerator {
        fields {
            pub m_Enumerable: crate::Unity::Hierarchy::HierarchyFlattenedChildrenEnumerable,
            pub m_End: i32,
            pub m_Depth: i32,
            pub m_Version: i32,
            pub m_Current: i32,
        }
        methods {
            inst fn MoveNext() -> bool;
            inst fn ThrowIfVersionChanged();
            inst fn _ctor(enumerable: crate::Unity::Hierarchy::HierarchyFlattenedChildrenEnumerable) = ".ctor";
            inst fn get_Current() -> crate::Unity::Hierarchy::HierarchyFlattenedNode as __il::ByRefMut<crate::Unity::Hierarchy::HierarchyFlattenedNode>;
        }
    }
}

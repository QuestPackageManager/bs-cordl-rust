use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyNodeTypeHandlerBaseEnumerable")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyNodeTypeHandlerBaseEnumerable", feature = "Unity+Hierarchy+HierarchyNodeTypeHandlerBaseEnumerable")]
    struct HierarchyNodeTypeHandlerBaseEnumerable {
        fields {
            pub m_Hierarchy: __il::Gc<crate::Unity::Hierarchy::Hierarchy>,
        }
        types {
            #[cfg(feature = "Unity+Hierarchy+HierarchyNodeTypeHandlerBaseEnumerable+Enumerator")]
            pub Enumerator = crate::Unity::Hierarchy::HierarchyNodeTypeHandlerBaseEnumerable_Enumerator;
        }
        methods {
            inst fn GetEnumerator() -> crate::Unity::Hierarchy::HierarchyNodeTypeHandlerBaseEnumerable_Enumerator;
            inst fn _ctor(hierarchy: __il::Gc<crate::Unity::Hierarchy::Hierarchy>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyNodeTypeHandlerBaseEnumerable+Enumerator")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyNodeTypeHandlerBaseEnumerable/Enumerator", feature = "Unity+Hierarchy+HierarchyNodeTypeHandlerBaseEnumerable+Enumerator")]
    struct HierarchyNodeTypeHandlerBaseEnumerable_Enumerator {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Handlers: __il::Gc<crate::System::Buffers::IMemoryOwner_1<crate::System::IntPtr>>,
            pub m_Count: i32,
            pub m_Index: i32,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn _ctor(hierarchy: __il::Gc<crate::Unity::Hierarchy::Hierarchy>) = ".ctor";
            inst fn get_Current() -> __il::Gc<crate::Unity::Hierarchy::HierarchyNodeTypeHandlerBase>;
        }
    }
}

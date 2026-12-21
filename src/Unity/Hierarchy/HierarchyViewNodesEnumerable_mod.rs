use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyViewNodesEnumerable")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyViewNodesEnumerable", feature = "Unity+Hierarchy+HierarchyViewNodesEnumerable")]
    struct HierarchyViewNodesEnumerable {
        fields {
            pub m_HierarchyViewModel: __il::Gc<crate::Unity::Hierarchy::HierarchyViewModel>,
            pub m_Predicate: __il::Gc<crate::Unity::Hierarchy::HierarchyViewNodesEnumerable_Predicate>,
            pub m_Flags: crate::Unity::Hierarchy::HierarchyNodeFlags,
        }
        types {
            #[cfg(feature = "Unity+Hierarchy+HierarchyViewNodesEnumerable+Enumerator")]
            pub Enumerator = crate::Unity::Hierarchy::HierarchyViewNodesEnumerable_Enumerator;
            #[cfg(feature = "Unity+Hierarchy+HierarchyViewNodesEnumerable+Predicate")]
            pub Predicate = crate::Unity::Hierarchy::HierarchyViewNodesEnumerable_Predicate;
        }
        methods {
            inst fn GetEnumerator() -> crate::Unity::Hierarchy::HierarchyViewNodesEnumerable_Enumerator;
            inst fn _ctor(viewModel: __il::Gc<crate::Unity::Hierarchy::HierarchyViewModel>, flags: crate::Unity::Hierarchy::HierarchyNodeFlags, predicate: __il::Gc<crate::Unity::Hierarchy::HierarchyViewNodesEnumerable_Predicate>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyViewNodesEnumerable+Enumerator")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyViewNodesEnumerable/Enumerator", feature = "Unity+Hierarchy+HierarchyViewNodesEnumerable+Enumerator")]
    struct HierarchyViewNodesEnumerable_Enumerator {
        fields {
            pub m_HierarchyFlattened: __il::Gc<crate::Unity::Hierarchy::HierarchyFlattened>,
            pub m_Predicate: __il::Gc<crate::Unity::Hierarchy::HierarchyViewNodesEnumerable_Predicate>,
            pub m_Flags: crate::Unity::Hierarchy::HierarchyNodeFlags,
            pub m_NodesPtr: __il::Gc<__il::Il2CppObject>,
            pub m_NodesCount: i32,
            pub m_Version: i32,
            pub m_Index: i32,
        }
        methods {
            inst fn MoveNext() -> bool;
            inst fn ThrowIfVersionChanged();
            inst fn _ctor(enumerable: crate::Unity::Hierarchy::HierarchyViewNodesEnumerable) = ".ctor";
            inst fn get_Current() -> __il::ByRefMut<crate::Unity::Hierarchy::HierarchyNode>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyViewNodesEnumerable+Predicate")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyViewNodesEnumerable/Predicate", feature = "Unity+Hierarchy+HierarchyViewNodesEnumerable+Predicate")]
    class HierarchyViewNodesEnumerable_Predicate: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, flags: crate::Unity::Hierarchy::HierarchyNodeFlags) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}

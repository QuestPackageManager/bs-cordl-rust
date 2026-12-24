use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyViewModelNodesEnumerable")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyViewModelNodesEnumerable", feature = "Unity+Hierarchy+HierarchyViewModelNodesEnumerable")]
    struct HierarchyViewModelNodesEnumerable {
        fields {
            pub m_HierarchyViewModel: __il::Gc<crate::Unity::Hierarchy::HierarchyViewModel>,
            pub m_Predicate: __il::Gc<crate::Unity::Hierarchy::HierarchyViewModelNodesEnumerable_Predicate>,
            pub m_Flags: crate::Unity::Hierarchy::HierarchyNodeFlags,
        }
        types {
            #[cfg(feature = "Unity+Hierarchy+HierarchyViewModelNodesEnumerable+Enumerator")]
            pub Enumerator = crate::Unity::Hierarchy::HierarchyViewModelNodesEnumerable_Enumerator;
            #[cfg(feature = "Unity+Hierarchy+HierarchyViewModelNodesEnumerable+Predicate")]
            pub Predicate = crate::Unity::Hierarchy::HierarchyViewModelNodesEnumerable_Predicate;
        }
        methods {
            inst fn GetEnumerator() -> crate::Unity::Hierarchy::HierarchyViewModelNodesEnumerable_Enumerator;
            inst fn _ctor(viewModel: __il::Gc<crate::Unity::Hierarchy::HierarchyViewModel>, flags: crate::Unity::Hierarchy::HierarchyNodeFlags, predicate: __il::Gc<crate::Unity::Hierarchy::HierarchyViewModelNodesEnumerable_Predicate>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyViewModelNodesEnumerable+Enumerator")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyViewModelNodesEnumerable/Enumerator", feature = "Unity+Hierarchy+HierarchyViewModelNodesEnumerable+Enumerator")]
    struct HierarchyViewModelNodesEnumerable_Enumerator {
        fields {
            pub m_HierarchyViewModel: __il::Gc<crate::Unity::Hierarchy::HierarchyViewModel>,
            pub m_Predicate: __il::Gc<crate::Unity::Hierarchy::HierarchyViewModelNodesEnumerable_Predicate>,
            pub m_Flags: crate::Unity::Hierarchy::HierarchyNodeFlags,
            pub m_FlattenedNodes: crate::Unity::Hierarchy::ReadOnlyNativeVector_1<crate::Unity::Hierarchy::HierarchyFlattenedNode>,
            pub m_Version: i32,
            pub m_Index: i32,
        }
        methods {
            inst fn MoveNext() -> bool;
            inst fn ThrowIfVersionChanged();
            inst fn _ctor(enumerable: crate::Unity::Hierarchy::HierarchyViewModelNodesEnumerable) = ".ctor";
            inst fn get_Current() -> crate::Unity::Hierarchy::HierarchyNode as __il::ByRefMut<crate::Unity::Hierarchy::HierarchyNode>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchyViewModelNodesEnumerable+Predicate")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchyViewModelNodesEnumerable/Predicate", feature = "Unity+Hierarchy+HierarchyViewModelNodesEnumerable+Predicate")]
    class HierarchyViewModelNodesEnumerable_Predicate: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(node: __il::ByRef<crate::Unity::Hierarchy::HierarchyNode>, flags: crate::Unity::Hierarchy::HierarchyNodeFlags) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}

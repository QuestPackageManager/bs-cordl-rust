use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ReadOnlyHierarchyViewModelList")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ReadOnlyHierarchyViewModelList", feature = "UnityEngine+UIElements+ReadOnlyHierarchyViewModelList")]
    class ReadOnlyHierarchyViewModelList: __il::Il2CppObject {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
            crate::System::Collections::IList,
        }
        fields {
            pub m_HierarchyViewModel: __il::Gc<crate::Unity::Hierarchy::HierarchyViewModel>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+ReadOnlyHierarchyViewModelList+Enumerator")]
            pub Enumerator = crate::UnityEngine::UIElements::ReadOnlyHierarchyViewModelList_Enumerator;
        }
        methods {
            inst fn Add(value: __il::Gc<__il::Il2CppObject>) -> i32;
            inst fn Clear();
            inst fn Contains(value: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn CopyTo(array: __il::Gc<crate::System::Array>, index: i32);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn IndexOf(value: __il::Gc<__il::Il2CppObject>) -> i32;
            inst fn Insert(index: i32, value: __il::Gc<__il::Il2CppObject>);
            ctor fn New(viewModel: __il::Gc<crate::Unity::Hierarchy::HierarchyViewModel>);
            inst fn Remove(value: __il::Gc<__il::Il2CppObject>);
            inst fn RemoveAt(index: i32);
            inst fn _ctor(viewModel: __il::Gc<crate::Unity::Hierarchy::HierarchyViewModel>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsFixedSize() -> bool;
            inst fn get_IsReadOnly() -> bool;
            inst fn get_IsSynchronized() -> bool;
            inst fn get_Item(index: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
            inst fn set_Item(index: i32, value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ReadOnlyHierarchyViewModelList+Enumerator")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ReadOnlyHierarchyViewModelList/Enumerator", feature = "UnityEngine+UIElements+ReadOnlyHierarchyViewModelList+Enumerator")]
    struct ReadOnlyHierarchyViewModelList_Enumerator {
        implements {
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub m_HierarchyViewModel: __il::Gc<crate::Unity::Hierarchy::HierarchyViewModel>,
            pub m_Enumerator: crate::Unity::Hierarchy::HierarchyViewModel_Enumerator,
        }
        methods {
            inst fn MoveNext() -> bool;
            inst fn Reset();
            inst fn _ctor(hierarchyViewModel: __il::Gc<crate::Unity::Hierarchy::HierarchyViewModel>) = ".ctor";
            inst fn get_Current() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}

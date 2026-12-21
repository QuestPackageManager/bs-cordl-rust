use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TreeViewItemData_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TreeViewItemData`1", feature = "UnityEngine+UIElements+TreeViewItemData_1")]
    struct TreeViewItemData_1<T> {
        fields {
            pub _id_k__BackingField: i32,
            pub m_Data: T,
            pub m_Children: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::UIElements::TreeViewItemData_1<T>>>,
        }
        methods {
            inst fn get_children() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::UIElements::TreeViewItemData_1<T>>>;
            inst fn get_data() -> T;
            inst fn get_id() -> i32;
        }
    }
}

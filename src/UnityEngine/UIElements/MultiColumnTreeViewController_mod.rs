use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MultiColumnTreeViewController")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "MultiColumnTreeViewController", feature = "UnityEngine+UIElements+MultiColumnTreeViewController")]
    class MultiColumnTreeViewController: crate::UnityEngine::UIElements::BaseTreeViewController, contract = MultiColumnTreeViewController_Methods {
        fields {
            pub m_ColumnController: __il::Gc<crate::UnityEngine::UIElements::MultiColumnController>,
        }
        methods {
            virtual(21) fn BindItem(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, index: i32);
            virtual(23) fn DestroyItem(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            virtual(8) fn Dispose();
            virtual(12) fn GetIdForIndex(index: i32) -> i32;
            virtual(11) fn GetIndexForId(id: i32) -> i32;
            virtual(13) fn GetItemForIndex(index: i32) -> __il::Gc<__il::Il2CppObject>;
            virtual(14) fn InvokeMakeItem(reusableItem: __il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>);
            virtual(20) fn MakeItem() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            ctor fn New(columns: __il::Gc<crate::UnityEngine::UIElements::Columns>, sortDescriptions: __il::Gc<crate::UnityEngine::UIElements::SortColumnDescriptions>, sortedColumns: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::SortColumnDescription>>>);
            virtual(19) fn PreRefresh();
            virtual(7) fn PrepareView();
            virtual(22) fn UnbindItem(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, index: i32);
            inst fn _ctor(columns: __il::Gc<crate::UnityEngine::UIElements::Columns>, sortDescriptions: __il::Gc<crate::UnityEngine::UIElements::SortColumnDescriptions>, sortedColumns: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::SortColumnDescription>>>) = ".ctor";
            inst fn get_columnController() -> __il::Gc<crate::UnityEngine::UIElements::MultiColumnController>;
        }
    }
}

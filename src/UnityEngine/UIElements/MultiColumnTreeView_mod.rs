use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MultiColumnTreeView")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "MultiColumnTreeView", feature = "UnityEngine+UIElements+MultiColumnTreeView")]
    class MultiColumnTreeView: crate::UnityEngine::UIElements::BaseTreeView {
        fields {
            pub m_Columns: __il::Gc<crate::UnityEngine::UIElements::Columns>,
            pub m_SortingMode: crate::UnityEngine::UIElements::ColumnSortingMode,
            pub m_SortColumnDescriptions: __il::Gc<crate::UnityEngine::UIElements::SortColumnDescriptions>,
            pub m_SortedColumns: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::SortColumnDescription>>>,
            pub columnSortingChanged: __il::Gc<crate::System::Action>,
            pub headerContextMenuPopulateEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::ContextualMenuPopulateEvent>, __il::Gc<crate::UnityEngine::UIElements::Column>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+MultiColumnTreeView+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::MultiColumnTreeView_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+MultiColumnTreeView+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::MultiColumnTreeView_UxmlTraits;
        }
        methods {
            inst fn ColumnsChanged(sender: __il::Gc<__il::Il2CppObject>, args: crate::UnityEngine::UIElements::BindablePropertyChangedEventArgs);
            virtual(146) fn CreateViewController() -> __il::Gc<crate::UnityEngine::UIElements::CollectionViewController>;
            virtual(145) fn CreateVirtualizationController();
            ctor fn New_0();
            ctor fn New_Columns1(columns: __il::Gc<crate::UnityEngine::UIElements::Columns>);
            inst fn RaiseColumnSortingChanged();
            inst fn RaiseHeaderContextMenuPopulate(evt: __il::Gc<crate::UnityEngine::UIElements::ContextualMenuPopulateEvent>, column: __il::Gc<crate::UnityEngine::UIElements::Column>);
            virtual(147) fn SetViewController(controller: __il::Gc<crate::UnityEngine::UIElements::CollectionViewController>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Columns1(columns: __il::Gc<crate::UnityEngine::UIElements::Columns>) = ".ctor";
            inst fn get_columns() -> __il::Gc<crate::UnityEngine::UIElements::Columns>;
            inst fn get_sortColumnDescriptions() -> __il::Gc<crate::UnityEngine::UIElements::SortColumnDescriptions>;
            inst fn get_sortingMode() -> crate::UnityEngine::UIElements::ColumnSortingMode;
            inst fn get_viewController() -> __il::Gc<crate::UnityEngine::UIElements::MultiColumnTreeViewController>;
            inst fn set_columns(value: __il::Gc<crate::UnityEngine::UIElements::Columns>);
            inst fn set_sortColumnDescriptions(value: __il::Gc<crate::UnityEngine::UIElements::SortColumnDescriptions>);
            inst fn set_sortingMode(value: crate::UnityEngine::UIElements::ColumnSortingMode);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MultiColumnTreeView+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "MultiColumnTreeView/UxmlFactory", feature = "UnityEngine+UIElements+MultiColumnTreeView+UxmlFactory")]
    class MultiColumnTreeView_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::MultiColumnTreeView>, __il::Gc<crate::UnityEngine::UIElements::MultiColumnTreeView_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MultiColumnTreeView+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "MultiColumnTreeView/UxmlTraits", feature = "UnityEngine+UIElements+MultiColumnTreeView+UxmlTraits")]
    class MultiColumnTreeView_UxmlTraits: crate::UnityEngine::UIElements::BaseTreeView_UxmlTraits {
        fields {
            pub m_SortingMode: __il::Gc<crate::UnityEngine::UIElements::UxmlEnumAttributeDescription_1<crate::UnityEngine::UIElements::ColumnSortingMode>>,
            pub m_Columns: __il::Gc<crate::UnityEngine::UIElements::UxmlObjectAttributeDescription_1<__il::Gc<crate::UnityEngine::UIElements::Columns>>>,
            pub m_SortColumnDescriptions: __il::Gc<crate::UnityEngine::UIElements::UxmlObjectAttributeDescription_1<__il::Gc<crate::UnityEngine::UIElements::SortColumnDescriptions>>>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}

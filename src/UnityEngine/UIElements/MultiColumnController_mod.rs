use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MultiColumnController")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "MultiColumnController", feature = "UnityEngine+UIElements+MultiColumnController")]
    class MultiColumnController: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub columnSortingChanged: __il::Gc<crate::System::Action>,
            pub headerContextMenuPopulateEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::ContextualMenuPopulateEvent>, __il::Gc<crate::UnityEngine::UIElements::Column>>>,
            pub m_SortedToSourceIndex: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub m_SourceToSortedIndex: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub m_SortingMode: crate::UnityEngine::UIElements::ColumnSortingMode,
            pub m_View: __il::Gc<crate::UnityEngine::UIElements::BaseVerticalCollectionView>,
            pub m_HeaderContainer: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_MultiColumnHeader: __il::Gc<crate::UnityEngine::UIElements::Internal::MultiColumnCollectionHeader>,
        }
        methods {
            static fn BindCellItem<T>(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, rowIndex: i32, column: __il::Gc<crate::UnityEngine::UIElements::Column>, item: T);
            inst fn BindItem<T>(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, index: i32, item: T);
            inst fn CombinedComparisonById(idA: i32, idB: i32) -> i32;
            inst fn CombinedComparisonByIndex(a: i32, b: i32) -> i32;
            static fn DefaultBindCellItem<T>(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, item: T);
            static fn DefaultMakeCellItem() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn DestroyItem(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn Dispose();
            static fn GetIndexFromList(index: i32, indices: __il::Gc<crate::System::Collections::Generic::List_1<i32>>) -> i32;
            inst fn GetSortedIndex(sourceIndex: i32) -> i32;
            inst fn GetSourceIndex(sortedIndex: i32) -> i32;
            inst fn MakeItem() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            ctor fn New(columns: __il::Gc<crate::UnityEngine::UIElements::Columns>, sortDescriptions: __il::Gc<crate::UnityEngine::UIElements::SortColumnDescriptions>, sortedColumns: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::SortColumnDescription>>>);
            inst fn OnColumnAdded(column: __il::Gc<crate::UnityEngine::UIElements::Column>, index: i32);
            inst fn OnColumnChanged(_cordl_type: crate::UnityEngine::UIElements::ColumnsDataType);
            inst fn OnColumnContainerGeometryChanged(evt: __il::Gc<crate::UnityEngine::UIElements::GeometryChangedEvent>);
            inst fn OnColumnRemoved(column: __il::Gc<crate::UnityEngine::UIElements::Column>);
            inst fn OnColumnReordered(column: __il::Gc<crate::UnityEngine::UIElements::Column>, from: i32, to: i32);
            inst fn OnColumnResized(index: i32, width: f32);
            inst fn OnColumnSortingChanged();
            inst fn OnColumnsChanged(column: __il::Gc<crate::UnityEngine::UIElements::Column>, _cordl_type: crate::UnityEngine::UIElements::ColumnDataType);
            inst fn OnContextMenuPopulateEvent(evt: __il::Gc<crate::UnityEngine::UIElements::ContextualMenuPopulateEvent>, column: __il::Gc<crate::UnityEngine::UIElements::Column>);
            inst fn OnHorizontalScrollerValueChanged(v: f32);
            inst fn OnViewDataRestored();
            inst fn OnViewportGeometryChanged(evt: __il::Gc<crate::UnityEngine::UIElements::GeometryChangedEvent>);
            inst fn PrepareView(collectionView: __il::Gc<crate::UnityEngine::UIElements::BaseVerticalCollectionView>);
            inst fn SortIfNeeded();
            static fn UnbindCellItem(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, rowIndex: i32, column: __il::Gc<crate::UnityEngine::UIElements::Column>);
            inst fn UnbindItem(element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, index: i32);
            inst fn UpdateContentContainer(collectionView: __il::Gc<crate::UnityEngine::UIElements::BaseVerticalCollectionView>);
            inst fn UpdateDragger();
            inst fn _ctor(columns: __il::Gc<crate::UnityEngine::UIElements::Columns>, sortDescriptions: __il::Gc<crate::UnityEngine::UIElements::SortColumnDescriptions>, sortedColumns: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::SortColumnDescription>>>) = ".ctor";
            inst fn add_columnSortingChanged(value: __il::Gc<crate::System::Action>);
            inst fn add_headerContextMenuPopulateEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::ContextualMenuPopulateEvent>, __il::Gc<crate::UnityEngine::UIElements::Column>>>);
            inst fn get_header() -> __il::Gc<crate::UnityEngine::UIElements::Internal::MultiColumnCollectionHeader>;
            inst fn get_sortingMode() -> crate::UnityEngine::UIElements::ColumnSortingMode;
            inst fn remove_columnSortingChanged(value: __il::Gc<crate::System::Action>);
            inst fn remove_headerContextMenuPopulateEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::ContextualMenuPopulateEvent>, __il::Gc<crate::UnityEngine::UIElements::Column>>>);
            inst fn set_sortingMode(value: crate::UnityEngine::UIElements::ColumnSortingMode);
        }
    }
}

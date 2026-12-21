use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Internal+MultiColumnCollectionHeader")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Internal", "MultiColumnCollectionHeader", feature = "UnityEngine+UIElements+Internal+MultiColumnCollectionHeader")]
    class MultiColumnCollectionHeader: crate::UnityEngine::UIElements::VisualElement {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_SortingEnabled: bool,
            pub m_SortedColumns: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::SortColumnDescription>>>,
            pub m_SortDescriptions: __il::Gc<crate::UnityEngine::UIElements::SortColumnDescriptions>,
            pub m_OldSortedColumnStates: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::Internal::MultiColumnCollectionHeader_SortedColumnState>>,
            pub m_SortingUpdatesTemporarilyDisabled: bool,
            pub m_ViewState: __il::Gc<crate::UnityEngine::UIElements::Internal::MultiColumnCollectionHeader_ViewState>,
            pub m_ApplyingViewState: bool,
            pub m_DoLayoutScheduled: bool,
            pub _columnDataMap_k__BackingField: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::UIElements::Column>, __il::Gc<crate::UnityEngine::UIElements::Internal::MultiColumnCollectionHeader_ColumnData>>>,
            pub _columnLayout_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::ColumnLayout>,
            pub _columnContainer_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub _resizeHandleContainer_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub _columns_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::Columns>,
            pub columnResized: __il::Gc<crate::System::Action_2<i32, f32>>,
            pub columnSortingChanged: __il::Gc<crate::System::Action>,
            pub contextMenuPopulateEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::ContextualMenuPopulateEvent>, __il::Gc<crate::UnityEngine::UIElements::Column>>>,
            pub viewDataRestored: __il::Gc<crate::System::Action>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+Internal+MultiColumnCollectionHeader+ColumnData")]
            pub ColumnData = crate::UnityEngine::UIElements::Internal::MultiColumnCollectionHeader_ColumnData;
            #[cfg(feature = "UnityEngine+UIElements+Internal+MultiColumnCollectionHeader+SortedColumnState")]
            pub SortedColumnState = crate::UnityEngine::UIElements::Internal::MultiColumnCollectionHeader_SortedColumnState;
            #[cfg(feature = "UnityEngine+UIElements+Internal+MultiColumnCollectionHeader+ViewState")]
            pub ViewState = crate::UnityEngine::UIElements::Internal::MultiColumnCollectionHeader_ViewState;
        }
        methods {
            inst fn ApplyColumnSorting();
            inst fn CleanupColumnData(data: __il::Gc<crate::UnityEngine::UIElements::Internal::MultiColumnCollectionHeader_ColumnData>);
            inst fn Dispose();
            inst fn DoLayout();
            ctor fn New(columns: __il::Gc<crate::UnityEngine::UIElements::Columns>, sortDescriptions: __il::Gc<crate::UnityEngine::UIElements::SortColumnDescriptions>, sortedColumns: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::SortColumnDescription>>>);
            inst fn OnColumnAdded_Column1(column: __il::Gc<crate::UnityEngine::UIElements::Column>) = "OnColumnAdded";
            inst fn OnColumnAdded_i32_0(column: __il::Gc<crate::UnityEngine::UIElements::Column>, index: i32) = "OnColumnAdded";
            inst fn OnColumnChanged(column: __il::Gc<crate::UnityEngine::UIElements::Column>, _cordl_type: crate::UnityEngine::UIElements::ColumnDataType);
            inst fn OnColumnClicked(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            inst fn OnColumnControlGeometryChanged(evt: __il::Gc<crate::UnityEngine::UIElements::GeometryChangedEvent>);
            inst fn OnColumnRemoved(column: __il::Gc<crate::UnityEngine::UIElements::Column>);
            inst fn OnColumnReordered(column: __il::Gc<crate::UnityEngine::UIElements::Column>, from: i32, to: i32);
            inst fn OnColumnResized(column: __il::Gc<crate::UnityEngine::UIElements::Column>);
            inst fn OnContextualMenuManipulator(evt: __il::Gc<crate::UnityEngine::UIElements::ContextualMenuPopulateEvent>);
            inst fn OnGeometryChanged(e: __il::Gc<crate::UnityEngine::UIElements::GeometryChangedEvent>);
            inst fn OnMoveManipulatorActivated(mover: __il::Gc<crate::UnityEngine::UIElements::Internal::ColumnMover>);
            virtual(132) fn OnViewDataReady();
            inst fn RaiseColumnResized(columnIndex: i32);
            inst fn RaiseColumnSortingChanged();
            inst fn ResizeToFit();
            inst fn SaveViewState();
            inst fn ScheduleDoLayout();
            inst fn ScrollHorizontally(horizontalOffset: f32);
            inst fn UpdateColumnControls();
            inst fn UpdateSortColumnDescriptionsOnClick(column: __il::Gc<crate::UnityEngine::UIElements::Column>, modifiers: crate::UnityEngine::EventModifiers);
            inst fn UpdateSortedColumns();
            inst fn UpdateSortingStatus();
            inst fn _OnContextualMenuManipulator_b__67_0(a: __il::Gc<crate::UnityEngine::UIElements::DropdownMenuAction>) = "<OnContextualMenuManipulator>b__67_0";
            inst fn _ctor(columns: __il::Gc<crate::UnityEngine::UIElements::Columns>, sortDescriptions: __il::Gc<crate::UnityEngine::UIElements::SortColumnDescriptions>, sortedColumns: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::SortColumnDescription>>>) = ".ctor";
            inst fn add_columnResized(value: __il::Gc<crate::System::Action_2<i32, f32>>);
            inst fn add_columnSortingChanged(value: __il::Gc<crate::System::Action>);
            inst fn add_contextMenuPopulateEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::ContextualMenuPopulateEvent>, __il::Gc<crate::UnityEngine::UIElements::Column>>>);
            inst fn add_viewDataRestored(value: __il::Gc<crate::System::Action>);
            inst fn get_columnContainer() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_columnDataMap() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::UIElements::Column>, __il::Gc<crate::UnityEngine::UIElements::Internal::MultiColumnCollectionHeader_ColumnData>>>;
            inst fn get_columnLayout() -> __il::Gc<crate::UnityEngine::UIElements::ColumnLayout>;
            inst fn get_columns() -> __il::Gc<crate::UnityEngine::UIElements::Columns>;
            inst fn get_isApplyingViewState() -> bool;
            inst fn get_resizeHandleContainer() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_sortDescriptions() -> __il::Gc<crate::UnityEngine::UIElements::SortColumnDescriptions>;
            inst fn get_sortedColumnReadonly() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::UnityEngine::UIElements::SortColumnDescription>>>;
            inst fn get_sortedColumns() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::UIElements::SortColumnDescription>>>;
            inst fn get_sortingEnabled() -> bool;
            inst fn remove_columnResized(value: __il::Gc<crate::System::Action_2<i32, f32>>);
            inst fn remove_columnSortingChanged(value: __il::Gc<crate::System::Action>);
            inst fn remove_contextMenuPopulateEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::UIElements::ContextualMenuPopulateEvent>, __il::Gc<crate::UnityEngine::UIElements::Column>>>);
            inst fn remove_viewDataRestored(value: __il::Gc<crate::System::Action>);
            inst fn set_sortDescriptions(value: __il::Gc<crate::UnityEngine::UIElements::SortColumnDescriptions>);
            inst fn set_sortingEnabled(value: bool);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+Internal+MultiColumnCollectionHeader+ColumnData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Internal", "MultiColumnCollectionHeader/ColumnData", feature = "UnityEngine+UIElements+Internal+MultiColumnCollectionHeader+ColumnData")]
    class MultiColumnCollectionHeader_ColumnData: __il::Il2CppObject {
        fields {
            pub _control_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::Internal::MultiColumnHeaderColumn>,
            pub _resizeHandle_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::Internal::MultiColumnHeaderColumnResizeHandle>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_control() -> __il::Gc<crate::UnityEngine::UIElements::Internal::MultiColumnHeaderColumn>;
            inst fn get_resizeHandle() -> __il::Gc<crate::UnityEngine::UIElements::Internal::MultiColumnHeaderColumnResizeHandle>;
            inst fn set_control(value: __il::Gc<crate::UnityEngine::UIElements::Internal::MultiColumnHeaderColumn>);
            inst fn set_resizeHandle(value: __il::Gc<crate::UnityEngine::UIElements::Internal::MultiColumnHeaderColumnResizeHandle>);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+Internal+MultiColumnCollectionHeader+SortedColumnState"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Internal", "MultiColumnCollectionHeader/SortedColumnState", feature = "UnityEngine+UIElements+Internal+MultiColumnCollectionHeader+SortedColumnState")]
    struct MultiColumnCollectionHeader_SortedColumnState {
        fields {
            pub columnDesc: __il::Gc<crate::UnityEngine::UIElements::SortColumnDescription>,
            pub direction: crate::UnityEngine::UIElements::SortDirection,
        }
        methods {
            inst fn _ctor(desc: __il::Gc<crate::UnityEngine::UIElements::SortColumnDescription>, dir: crate::UnityEngine::UIElements::SortDirection) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+Internal+MultiColumnCollectionHeader+ViewState"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Internal", "MultiColumnCollectionHeader/ViewState", feature = "UnityEngine+UIElements+Internal+MultiColumnCollectionHeader+ViewState")]
    class MultiColumnCollectionHeader_ViewState: __il::Il2CppObject {
        fields {
            pub m_HasPersistedData: bool,
            pub m_SortDescriptions: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::SortColumnDescription>>>,
            pub m_OrderedColumnStates: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::Internal::MultiColumnCollectionHeader_ViewState_ColumnState>>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+Internal+MultiColumnCollectionHeader+ViewState+ColumnState")]
            pub ColumnState = crate::UnityEngine::UIElements::Internal::MultiColumnCollectionHeader_ViewState_ColumnState;
        }
        methods {
            inst fn Apply(header: __il::Gc<crate::UnityEngine::UIElements::Internal::MultiColumnCollectionHeader>);
            ctor fn New();
            inst fn Save(header: __il::Gc<crate::UnityEngine::UIElements::Internal::MultiColumnCollectionHeader>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+Internal+MultiColumnCollectionHeader+ViewState+ColumnState"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Internal", "MultiColumnCollectionHeader/ViewState/ColumnState", feature = "UnityEngine+UIElements+Internal+MultiColumnCollectionHeader+ViewState+ColumnState")]
    struct MultiColumnCollectionHeader_ViewState_ColumnState {
        fields {
            pub index: i32,
            pub name: __il::Gc<__il::Il2CppString>,
            pub actualWidth: f32,
            pub width: crate::UnityEngine::UIElements::Length,
            pub visible: bool,
        }
    }
}

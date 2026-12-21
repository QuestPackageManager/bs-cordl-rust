use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ColumnLayout")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ColumnLayout", feature = "UnityEngine+UIElements+ColumnLayout")]
    class ColumnLayout: __il::Il2CppObject {
        fields {
            pub m_StretchableColumns: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>,
            pub m_FixedColumns: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>,
            pub m_RelativeWidthColumns: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>,
            pub m_MixedWidthColumns: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>,
            pub m_Columns: __il::Gc<crate::UnityEngine::UIElements::Columns>,
            pub m_ColumnsWidth: f32,
            pub m_ColumnsWidthDirty: bool,
            pub m_MaxColumnsWidth: f32,
            pub m_MinColumnsWidth: f32,
            pub m_IsDirty: bool,
            pub m_PreviousWidth: f32,
            pub m_LayoutWidth: f32,
            pub m_DragResizeInPreviewMode: bool,
            pub m_DragResizing: bool,
            pub m_DragStartPos: f32,
            pub m_DragLastPos: f32,
            pub m_DragInitialColumnWidth: f32,
            pub m_DragStretchableColumns: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>,
            pub m_DragRelativeColumns: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>,
            pub m_DragFixedColumns: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>,
            pub m_PreviewDesiredWidths: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::UIElements::Column>, f32>>,
            pub layoutRequested: __il::Gc<crate::System::Action>,
        }
        methods {
            inst fn BeginDragResize(column: __il::Gc<crate::UnityEngine::UIElements::Column>, pos: f32, previewMode: bool);
            inst fn ClearCache();
            inst fn Dirty();
            inst fn DistributeExcess(stretchableColumns: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>, fixedColumns: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>, relativeWidthColumns: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>, delta: __il::ByRefMut<f32>, resizeToFit: bool, dragResize: bool);
            inst fn DistributeOverflow(stretchableColumns: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>, fixedColumns: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>, relativeWidthColumns: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>, delta: __il::ByRefMut<f32>, resizeToFit: bool, dragResize: bool);
            inst fn DoLayout(width: f32);
            inst fn DragResize(column: __il::Gc<crate::UnityEngine::UIElements::Column>, pos: f32);
            inst fn EndDragResize(column: __il::Gc<crate::UnityEngine::UIElements::Column>, cancelled: bool);
            inst fn GetDesiredPosition(column: __il::Gc<crate::UnityEngine::UIElements::Column>) -> f32;
            inst fn GetDesiredWidth(c: __il::Gc<crate::UnityEngine::UIElements::Column>) -> f32;
            static fn IsClamped(value: f32, min: f32, max: f32) -> bool;
            inst fn MakeRoomForColumn(column: __il::Gc<crate::UnityEngine::UIElements::Column>);
            ctor fn New(columns: __il::Gc<crate::UnityEngine::UIElements::Columns>);
            inst fn OnColumnAdded(column: __il::Gc<crate::UnityEngine::UIElements::Column>, index: i32);
            inst fn OnColumnChanged(column: __il::Gc<crate::UnityEngine::UIElements::Column>, _cordl_type: crate::UnityEngine::UIElements::ColumnDataType);
            inst fn OnColumnRemoved(column: __il::Gc<crate::UnityEngine::UIElements::Column>);
            inst fn OnColumnReordered(column: __il::Gc<crate::UnityEngine::UIElements::Column>, from: i32, to: i32);
            inst fn OnColumnResized(column: __il::Gc<crate::UnityEngine::UIElements::Column>);
            inst fn RecomputeToDesiredWidth_Column1(column: __il::Gc<crate::UnityEngine::UIElements::Column>, distributedDelta: f32, setDesiredWidthOnly: bool, distributeOverflow: bool) -> f32 = "RecomputeToDesiredWidth";
            inst fn RecomputeToDesiredWidth_List_1_0(columns: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>, distributedDelta: f32, setDesiredWidthOnly: bool, distributeOverflow: bool) -> f32 = "RecomputeToDesiredWidth";
            inst fn RecomputeToMaxWidth(columns: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>, distributedDelta: f32, setDesiredWidthOnly: bool) -> f32;
            inst fn RecomputeToMaxWidthProportionally(columns: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>, distributedDelta: f32, setDesiredWidthOnly: bool) -> f32;
            inst fn RecomputeToMinWidth(columns: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>, distributedDelta: f32, setDesiredWidthOnly: bool) -> f32;
            inst fn RecomputeToMinWidthProportionally(columns: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>, distributedDelta: f32, setDesiredWidthOnly: bool) -> f32;
            inst fn RequiresLayoutUpdate(_cordl_type: crate::UnityEngine::UIElements::ColumnDataType) -> bool;
            inst fn ResizeColumn(column: __il::Gc<crate::UnityEngine::UIElements::Column>, width: f32, setDesiredWidthOnly: bool);
            inst fn ResizeToFit(width: f32);
            inst fn StretchResizeColumns(stretchableColumns: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>, fixedColumns: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>, relativeWidthColumns: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::Column>>>, delta: __il::ByRefMut<f32>, resizeToFit: bool, dragResize: bool);
            inst fn UpdateCache();
            inst fn UpdateMinAndMaxColumnsWidth();
            inst fn _DoLayout_b__50_0(c1: __il::Gc<crate::UnityEngine::UIElements::Column>, c2: __il::Gc<crate::UnityEngine::UIElements::Column>) -> i32 = "<DoLayout>b__50_0";
            inst fn _DoLayout_b__50_1(c1: __il::Gc<crate::UnityEngine::UIElements::Column>, c2: __il::Gc<crate::UnityEngine::UIElements::Column>) -> i32 = "<DoLayout>b__50_1";
            inst fn _RecomputeToMaxWidthProportionally_b__54_0(c1: __il::Gc<crate::UnityEngine::UIElements::Column>, c2: __il::Gc<crate::UnityEngine::UIElements::Column>) -> i32 = "<RecomputeToMaxWidthProportionally>b__54_0";
            inst fn _RecomputeToMinWidthProportionally_b__55_0(c1: __il::Gc<crate::UnityEngine::UIElements::Column>, c2: __il::Gc<crate::UnityEngine::UIElements::Column>) -> i32 = "<RecomputeToMinWidthProportionally>b__55_0";
            inst fn _ctor(columns: __il::Gc<crate::UnityEngine::UIElements::Columns>) = ".ctor";
            inst fn add_layoutRequested(value: __il::Gc<crate::System::Action>);
            inst fn get_columns() -> __il::Gc<crate::UnityEngine::UIElements::Columns>;
            inst fn get_columnsWidth() -> f32;
            inst fn get_hasRelativeWidthColumns() -> bool;
            inst fn get_hasStretchableColumns() -> bool;
            inst fn get_layoutWidth() -> f32;
            inst fn get_maxColumnsWidth() -> f32;
            inst fn get_minColumnsWidth() -> f32;
            inst fn remove_layoutRequested(value: __il::Gc<crate::System::Action>);
        }
    }
}

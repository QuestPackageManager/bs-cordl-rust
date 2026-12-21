use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Internal+ColumnResizer")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Internal", "ColumnResizer", feature = "UnityEngine+UIElements+Internal+ColumnResizer")]
    class ColumnResizer: crate::UnityEngine::UIElements::PointerManipulator, fields_at = 0x24 {
        fields {
            pub m_Start: crate::UnityEngine::Vector2,
            pub m_Active: bool,
            pub m_Resizing: bool,
            pub m_Header: __il::Gc<crate::UnityEngine::UIElements::Internal::MultiColumnCollectionHeader>,
            pub m_Column: __il::Gc<crate::UnityEngine::UIElements::Column>,
            pub m_PreviewElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub _columnLayout_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::ColumnLayout>,
            pub _preview_k__BackingField: bool,
        }
        methods {
            inst fn BeginDragResize(pos: f32);
            inst fn DragResize(pos: f32);
            inst fn EndDragResize(pos: f32, cancelled: bool);
            ctor fn New(column: __il::Gc<crate::UnityEngine::UIElements::Column>);
            inst fn OnKeyDown(e: __il::Gc<crate::UnityEngine::UIElements::KeyDownEvent>);
            inst fn OnPointerDown(e: __il::Gc<crate::UnityEngine::UIElements::PointerDownEvent>);
            inst fn OnPointerMove(e: __il::Gc<crate::UnityEngine::UIElements::PointerMoveEvent>);
            inst fn OnPointerUp(e: __il::Gc<crate::UnityEngine::UIElements::PointerUpEvent>);
            virtual(5) fn RegisterCallbacksOnTarget();
            virtual(6) fn UnregisterCallbacksFromTarget();
            inst fn UpdatePreviewPosition();
            inst fn _ctor(column: __il::Gc<crate::UnityEngine::UIElements::Column>) = ".ctor";
            inst fn get_columnLayout() -> __il::Gc<crate::UnityEngine::UIElements::ColumnLayout>;
            inst fn get_preview() -> bool;
            inst fn set_columnLayout(value: __il::Gc<crate::UnityEngine::UIElements::ColumnLayout>);
            inst fn set_preview(value: bool);
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Internal+ColumnMover")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Internal", "ColumnMover", feature = "UnityEngine+UIElements+Internal+ColumnMover")]
    class ColumnMover: crate::UnityEngine::UIElements::PointerManipulator, fields_at = 0x24 {
        fields {
            pub m_StartPos: f32,
            pub m_LastPos: f32,
            pub m_Active: bool,
            pub m_Moving: bool,
            pub m_Cancelled: bool,
            pub m_Header: __il::Gc<crate::UnityEngine::UIElements::Internal::MultiColumnCollectionHeader>,
            pub m_PreviewElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_LocationPreviewElement: __il::Gc<crate::UnityEngine::UIElements::Internal::MultiColumnHeaderColumnMoveLocationPreview>,
            pub m_ColumnToMove: __il::Gc<crate::UnityEngine::UIElements::Column>,
            pub m_ColumnToMovePos: f32,
            pub m_ColumnToMoveWidth: f32,
            pub m_DestinationColumn: __il::Gc<crate::UnityEngine::UIElements::Column>,
            pub m_MoveBeforeDestination: bool,
            pub _columnLayout_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::ColumnLayout>,
            pub activeChanged: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::Internal::ColumnMover>>>,
            pub movingChanged: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::Internal::ColumnMover>>>,
        }
        methods {
            inst fn BeginDragMove(pos: f32);
            inst fn DragMove(pos: f32);
            inst fn EndDragMove(cancelled: bool);
            ctor fn New();
            inst fn OnKeyDown(e: __il::Gc<crate::UnityEngine::UIElements::KeyDownEvent>);
            inst fn OnPointerCancel(evt: __il::Gc<crate::UnityEngine::UIElements::PointerCancelEvent>);
            inst fn OnPointerCaptureOut(evt: __il::Gc<crate::UnityEngine::UIElements::PointerCaptureOutEvent>);
            inst fn OnPointerDown(evt: __il::Gc<crate::UnityEngine::UIElements::PointerDownEvent>);
            inst fn OnPointerMove(evt: __il::Gc<crate::UnityEngine::UIElements::PointerMoveEvent>);
            inst fn OnPointerUp(evt: __il::Gc<crate::UnityEngine::UIElements::PointerUpEvent>);
            inst fn ProcessCancelEvent(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, pointerId: i32);
            inst fn ProcessDownEvent(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, localPosition: crate::UnityEngine::Vector2, pointerId: i32);
            inst fn ProcessMoveEvent(e: __il::Gc<crate::UnityEngine::UIElements::EventBase>, localPosition: crate::UnityEngine::Vector2);
            inst fn ProcessUpEvent(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, localPosition: crate::UnityEngine::Vector2, pointerId: i32);
            virtual(5) fn RegisterCallbacksOnTarget();
            virtual(6) fn UnregisterCallbacksFromTarget();
            inst fn UpdateMoveLocation();
            inst fn UpdatePreviewPosition();
            inst fn _ctor() = ".ctor";
            inst fn add_activeChanged(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::Internal::ColumnMover>>>);
            inst fn add_movingChanged(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::Internal::ColumnMover>>>);
            inst fn get_active() -> bool;
            inst fn get_columnLayout() -> __il::Gc<crate::UnityEngine::UIElements::ColumnLayout>;
            inst fn get_moving() -> bool;
            inst fn remove_activeChanged(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::Internal::ColumnMover>>>);
            inst fn remove_movingChanged(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::Internal::ColumnMover>>>);
            inst fn set_active(value: bool);
            inst fn set_columnLayout(value: __il::Gc<crate::UnityEngine::UIElements::ColumnLayout>);
            inst fn set_moving(value: bool);
        }
    }
}

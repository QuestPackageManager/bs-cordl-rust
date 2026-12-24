use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DragEventsProcessor")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DragEventsProcessor", feature = "UnityEngine+UIElements+DragEventsProcessor")]
    class DragEventsProcessor: __il::Il2CppObject, contract = DragEventsProcessor_Methods {
        fields {
            pub m_IsRegistered: bool,
            pub m_DragState: crate::UnityEngine::UIElements::DragEventsProcessor_DragState,
            pub m_Start: crate::UnityEngine::Vector3,
            pub m_PendingPerformDrag: bool,
            pub m_Target: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+DragEventsProcessor+DragState")]
            pub DragState = crate::UnityEngine::UIElements::DragEventsProcessor_DragState;
        }
        methods {
            abstract(6) fn CanStartDrag(pointerPosition: crate::UnityEngine::Vector3, modifiers: crate::UnityEngine::EventModifiers) -> bool;
            inst fn CancelDragAndDrop(releaseCapturePointerId: i32);
            abstract(10) fn ClearDragAndDropUI(dragCancelled: bool);
            inst fn GetDropTarget(position: crate::UnityEngine::Vector2) -> __il::Gc<crate::UnityEngine::UIElements::DragEventsProcessor>;
            ctor fn New(target: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            abstract(9) fn OnDrop(pointerPosition: crate::UnityEngine::Vector3, modifiers: crate::UnityEngine::EventModifiers);
            inst fn OnGeometryChanged(evt: __il::Gc<crate::UnityEngine::UIElements::GeometryChangedEvent>);
            inst fn OnPointerCancelEvent(evt: __il::Gc<crate::UnityEngine::UIElements::PointerCancelEvent>);
            inst fn OnPointerCapturedOut(evt: __il::Gc<crate::UnityEngine::UIElements::PointerCaptureOutEvent>);
            inst fn OnPointerDownEvent(evt: __il::Gc<crate::UnityEngine::UIElements::PointerDownEvent>);
            inst fn OnPointerLeaveEvent(evt: __il::Gc<crate::UnityEngine::UIElements::PointerLeaveEvent>);
            inst fn OnPointerMoveEvent(evt: __il::Gc<crate::UnityEngine::UIElements::PointerMoveEvent>);
            inst fn OnPointerOutEvent(evt: __il::Gc<crate::UnityEngine::UIElements::PointerOutEvent>);
            inst fn OnPointerUpEvent(evt: __il::Gc<crate::UnityEngine::UIElements::PointerUpEvent>);
            inst fn RegisterCallbacksFromTarget_1() = "RegisterCallbacksFromTarget";
            inst fn RegisterCallbacksFromTarget_AttachToPanelEvent0(evt: __il::Gc<crate::UnityEngine::UIElements::AttachToPanelEvent>) = "RegisterCallbacksFromTarget";
            abstract(7) fn StartDrag(pointerPosition: crate::UnityEngine::Vector3, modifiers: crate::UnityEngine::EventModifiers) -> crate::UnityEngine::UIElements::StartDragArgs;
            inst fn UnregisterCallbacksFromTarget_DetachFromPanelEvent0(evt: __il::Gc<crate::UnityEngine::UIElements::DetachFromPanelEvent>) = "UnregisterCallbacksFromTarget";
            inst fn UnregisterCallbacksFromTarget__cordl_bool1(unregisterPanelEvents: bool) = "UnregisterCallbacksFromTarget";
            abstract(8) fn UpdateDrag(pointerPosition: crate::UnityEngine::Vector3, modifiers: crate::UnityEngine::EventModifiers);
            inst fn _ctor(target: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) = ".ctor";
            inst fn get_dragAndDrop() -> __il::Gc<crate::UnityEngine::UIElements::IDragAndDrop>;
            virtual(5) fn get_isEditorContext() -> bool;
            virtual(4) fn get_supportsDragEvents() -> bool;
            inst fn get_useDragEvents() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DragEventsProcessor+DragState")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DragEventsProcessor/DragState")]
    enum DragEventsProcessor_DragState: i32 {
        CanStartDrag = 1i32,
        Dragging = 2i32,
        None = 0i32,
    }
}

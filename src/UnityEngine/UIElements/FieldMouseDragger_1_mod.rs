use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+FieldMouseDragger_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "FieldMouseDragger`1", feature = "UnityEngine+UIElements+FieldMouseDragger_1")]
    class FieldMouseDragger_1<T>: crate::UnityEngine::UIElements::BaseFieldMouseDragger {
        fields {
            pub m_DrivenField: __il::Gc<crate::UnityEngine::UIElements::IValueField_1<T>>,
            pub m_DragElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_DragHotZone: crate::UnityEngine::Rect,
            pub _dragging_k__BackingField: bool,
            pub _startValue_k__BackingField: T,
        }
        methods {
            inst fn CanStartDrag(button: i32, localPosition: crate::UnityEngine::Vector2) -> bool;
            ctor fn New(drivenField: __il::Gc<crate::UnityEngine::UIElements::IValueField_1<T>>);
            inst fn ProcessDownEvent(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            inst fn ProcessMoveEvent(shiftKey: bool, altKey: bool, deltaPosition: crate::UnityEngine::Vector2);
            inst fn ProcessUpEvent(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, pointerId: i32);
            inst fn SetDragZone(dragElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, hotZone: crate::UnityEngine::Rect);
            inst fn UpdateValueOnKeyDown(evt: __il::Gc<crate::UnityEngine::UIElements::KeyDownEvent>);
            inst fn UpdateValueOnPointerDown(evt: __il::Gc<crate::UnityEngine::UIElements::PointerDownEvent>);
            inst fn UpdateValueOnPointerMove(evt: __il::Gc<crate::UnityEngine::UIElements::PointerMoveEvent>);
            inst fn UpdateValueOnPointerUp(evt: __il::Gc<crate::UnityEngine::UIElements::PointerUpEvent>);
            inst fn _ctor(drivenField: __il::Gc<crate::UnityEngine::UIElements::IValueField_1<T>>) = ".ctor";
            inst fn get_dragging() -> bool;
            inst fn get_startValue() -> T;
            inst fn set_dragging(value: bool);
            inst fn set_startValue(value: T);
        }
    }
}

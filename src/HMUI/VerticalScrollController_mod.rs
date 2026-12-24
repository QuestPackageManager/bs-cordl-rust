use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+VerticalScrollController")]
cordl_type! {
    #[il2cpp("HMUI", "VerticalScrollController", feature = "HMUI+VerticalScrollController")]
    class VerticalScrollController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::UnityEngine::EventSystems::IDragHandler,
            crate::UnityEngine::EventSystems::IEventSystemHandler,
            crate::UnityEngine::EventSystems::IInitializePotentialDragHandler,
            crate::UnityEngine::EventSystems::IPointerDownHandler,
        }
        fields {
            pub updateScrollPositionEvent: __il::Gc<crate::System::Action_1<f32>>,
            pub _verticalScrollIndicator: __il::Gc<crate::HMUI::VerticalScrollIndicator>,
            pub _scrollRectTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _handleRectTransform: __il::Gc<crate::UnityEngine::RectTransform>,
        }
        methods {
            inst fn Awake();
            static fn GetDragPosition(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>, scrollRect: crate::UnityEngine::Rect, handleRect: crate::UnityEngine::Rect) -> f32;
            ctor fn New();
            inst fn OnDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn OnInitializePotentialDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn OnPointerDown(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn OnValidate();
            inst fn _ctor() = ".ctor";
            inst fn add_updateScrollPositionEvent(value: __il::Gc<crate::System::Action_1<f32>>);
            inst fn remove_updateScrollPositionEvent(value: __il::Gc<crate::System::Action_1<f32>>);
        }
    }
}

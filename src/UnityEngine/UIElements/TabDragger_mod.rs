use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TabDragger")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TabDragger", feature = "UnityEngine+UIElements+TabDragger")]
    class TabDragger: crate::UnityEngine::UIElements::PointerManipulator, fields_at = 0x24 {
        fields {
            pub m_StartPos: f32,
            pub m_LastPos: f32,
            pub m_Moving: bool,
            pub m_Cancelled: bool,
            pub m_Header: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_TabView: __il::Gc<crate::UnityEngine::UIElements::TabView>,
            pub m_PreviewElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_LocationPreviewElement: __il::Gc<crate::UnityEngine::UIElements::TabDragLocationPreview>,
            pub m_TabToMove: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_TabToMovePos: f32,
            pub m_DestinationTab: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_MoveBeforeDestination: bool,
            pub m_DraggingPointerId: i32,
            pub _tabLayout_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::TabLayout>,
            pub _active_k__BackingField: bool,
            pub _isVertical_k__BackingField: bool,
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
            inst fn get_active() -> bool;
            inst fn get_isVertical() -> bool;
            inst fn get_moving() -> bool;
            inst fn get_tabLayout() -> __il::Gc<crate::UnityEngine::UIElements::TabLayout>;
            inst fn set_active(value: bool);
            inst fn set_isVertical(value: bool);
            inst fn set_moving(value: bool);
            inst fn set_tabLayout(value: __il::Gc<crate::UnityEngine::UIElements::TabLayout>);
        }
    }
}

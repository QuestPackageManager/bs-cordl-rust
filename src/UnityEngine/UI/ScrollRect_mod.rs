use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+ScrollRect")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "ScrollRect", feature = "UnityEngine+UI+ScrollRect")]
    class ScrollRect: crate::UnityEngine::EventSystems::UIBehaviour, marker = UnityObject {
        implements {
            crate::UnityEngine::EventSystems::IBeginDragHandler,
            crate::UnityEngine::EventSystems::IDragHandler,
            crate::UnityEngine::EventSystems::IEndDragHandler,
            crate::UnityEngine::EventSystems::IEventSystemHandler,
            crate::UnityEngine::EventSystems::IInitializePotentialDragHandler,
            crate::UnityEngine::EventSystems::IScrollHandler,
            crate::UnityEngine::UI::ICanvasElement,
            crate::UnityEngine::UI::ILayoutController,
            crate::UnityEngine::UI::ILayoutElement,
            crate::UnityEngine::UI::ILayoutGroup,
        }
        fields {
            pub m_Content: __il::Gc<crate::UnityEngine::RectTransform>,
            pub m_Horizontal: bool,
            pub m_Vertical: bool,
            pub m_MovementType: crate::UnityEngine::UI::ScrollRect_MovementType,
            pub m_Elasticity: f32,
            pub m_Inertia: bool,
            pub m_DecelerationRate: f32,
            pub m_ScrollSensitivity: f32,
            pub m_Viewport: __il::Gc<crate::UnityEngine::RectTransform>,
            pub m_HorizontalScrollbar: __il::Gc<crate::UnityEngine::UI::Scrollbar>,
            pub m_VerticalScrollbar: __il::Gc<crate::UnityEngine::UI::Scrollbar>,
            pub m_HorizontalScrollbarVisibility: crate::UnityEngine::UI::ScrollRect_ScrollbarVisibility,
            pub m_VerticalScrollbarVisibility: crate::UnityEngine::UI::ScrollRect_ScrollbarVisibility,
            pub m_HorizontalScrollbarSpacing: f32,
            pub m_VerticalScrollbarSpacing: f32,
            pub m_OnValueChanged: __il::Gc<crate::UnityEngine::UI::ScrollRect_ScrollRectEvent>,
            pub m_PointerStartLocalCursor: crate::UnityEngine::Vector2,
            pub m_ContentStartPosition: crate::UnityEngine::Vector2,
            pub m_ViewRect: __il::Gc<crate::UnityEngine::RectTransform>,
            pub m_ContentBounds: crate::UnityEngine::Bounds,
            pub m_ViewBounds: crate::UnityEngine::Bounds,
            pub m_Velocity: crate::UnityEngine::Vector2,
            pub m_Dragging: bool,
            pub m_Scrolling: bool,
            pub m_PrevPosition: crate::UnityEngine::Vector2,
            pub m_PrevContentBounds: crate::UnityEngine::Bounds,
            pub m_PrevViewBounds: crate::UnityEngine::Bounds,
            pub m_HasRebuiltLayout: bool,
            pub m_HSliderExpand: bool,
            pub m_VSliderExpand: bool,
            pub m_HSliderHeight: f32,
            pub m_VSliderWidth: f32,
            pub m_Rect: __il::Gc<crate::UnityEngine::RectTransform>,
            pub m_HorizontalScrollbarRect: __il::Gc<crate::UnityEngine::RectTransform>,
            pub m_VerticalScrollbarRect: __il::Gc<crate::UnityEngine::RectTransform>,
            pub m_Tracker: crate::UnityEngine::DrivenRectTransformTracker,
            pub m_Corners: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
        }
        types {
            #[cfg(feature = "UnityEngine+UI+ScrollRect+MovementType")]
            pub MovementType = crate::UnityEngine::UI::ScrollRect_MovementType;
            #[cfg(feature = "UnityEngine+UI+ScrollRect+ScrollRectEvent")]
            pub ScrollRectEvent = crate::UnityEngine::UI::ScrollRect_ScrollRectEvent;
            #[cfg(feature = "UnityEngine+UI+ScrollRect+ScrollbarVisibility")]
            pub ScrollbarVisibility = crate::UnityEngine::UI::ScrollRect_ScrollbarVisibility;
        }
        methods {
            static fn AdjustBounds(viewBounds: __il::ByRefMut<crate::UnityEngine::Bounds>, contentPivot: __il::ByRefMut<crate::UnityEngine::Vector2>, contentSize: __il::ByRefMut<crate::UnityEngine::Vector3>, contentPos: __il::ByRefMut<crate::UnityEngine::Vector3>);
            virtual(50) fn CalculateLayoutInputHorizontal();
            virtual(51) fn CalculateLayoutInputVertical();
            inst fn CalculateOffset(delta: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2;
            inst fn EnsureLayoutHasRebuilt();
            inst fn GetBounds() -> crate::UnityEngine::Bounds;
            virtual(40) fn GraphicUpdateComplete();
            static fn InternalCalculateOffset(viewBounds: __il::ByRefMut<crate::UnityEngine::Bounds>, contentBounds: __il::ByRefMut<crate::UnityEngine::Bounds>, horizontal: bool, vertical: bool, movementType: crate::UnityEngine::UI::ScrollRect_MovementType, delta: __il::ByRefMut<crate::UnityEngine::Vector2>) -> crate::UnityEngine::Vector2;
            static fn InternalGetBounds(corners: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>, viewWorldToLocalMatrix: __il::ByRefMut<crate::UnityEngine::Matrix4x4>) -> crate::UnityEngine::Bounds;
            virtual(9) fn IsActive() -> bool;
            virtual(48) fn LateUpdate();
            virtual(39) fn LayoutComplete();
            ctor fn New();
            virtual(44) fn OnBeginDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(7) fn OnDisable();
            virtual(46) fn OnDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(5) fn OnEnable();
            virtual(45) fn OnEndDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(43) fn OnInitializePotentialDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(10) fn OnRectTransformDimensionsChange();
            virtual(42) fn OnScroll(data: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(38) fn Rebuild(executing: crate::UnityEngine::UI::CanvasUpdate);
            static fn RubberDelta(overStretching: f32, viewSize: f32) -> f32;
            virtual(47) fn SetContentAnchoredPosition(position: crate::UnityEngine::Vector2);
            inst fn SetDirty();
            inst fn SetDirtyCaching();
            inst fn SetHorizontalNormalizedPosition(value: f32);
            virtual(59) fn SetLayoutHorizontal();
            virtual(60) fn SetLayoutVertical();
            virtual(49) fn SetNormalizedPosition(value: f32, axis: i32);
            inst fn SetVerticalNormalizedPosition(value: f32);
            virtual(41) fn StopMovement();
            inst fn UnityEngine_UI_ICanvasElement_get_transform() -> __il::Gc<crate::UnityEngine::Transform> = "UnityEngine.UI.ICanvasElement.get_transform";
            inst fn UpdateBounds();
            inst fn UpdateCachedData();
            static fn UpdateOneScrollbarVisibility(xScrollingNeeded: bool, xAxisEnabled: bool, scrollbarVisibility: crate::UnityEngine::UI::ScrollRect_ScrollbarVisibility, scrollbar: __il::Gc<crate::UnityEngine::UI::Scrollbar>);
            inst fn UpdatePrevData();
            inst fn UpdateScrollbarLayout();
            inst fn UpdateScrollbarVisibility();
            inst fn UpdateScrollbars(offset: crate::UnityEngine::Vector2);
            inst fn _ctor() = ".ctor";
            inst fn get_content() -> __il::Gc<crate::UnityEngine::RectTransform>;
            inst fn get_decelerationRate() -> f32;
            inst fn get_elasticity() -> f32;
            virtual(57) fn get_flexibleHeight() -> f32;
            virtual(54) fn get_flexibleWidth() -> f32;
            inst fn get_hScrollingNeeded() -> bool;
            inst fn get_horizontal() -> bool;
            inst fn get_horizontalNormalizedPosition() -> f32;
            inst fn get_horizontalScrollbar() -> __il::Gc<crate::UnityEngine::UI::Scrollbar>;
            inst fn get_horizontalScrollbarSpacing() -> f32;
            inst fn get_horizontalScrollbarVisibility() -> crate::UnityEngine::UI::ScrollRect_ScrollbarVisibility;
            inst fn get_inertia() -> bool;
            virtual(58) fn get_layoutPriority() -> i32;
            virtual(55) fn get_minHeight() -> f32;
            virtual(52) fn get_minWidth() -> f32;
            inst fn get_movementType() -> crate::UnityEngine::UI::ScrollRect_MovementType;
            inst fn get_normalizedPosition() -> crate::UnityEngine::Vector2;
            inst fn get_onValueChanged() -> __il::Gc<crate::UnityEngine::UI::ScrollRect_ScrollRectEvent>;
            virtual(56) fn get_preferredHeight() -> f32;
            virtual(53) fn get_preferredWidth() -> f32;
            inst fn get_rectTransform() -> __il::Gc<crate::UnityEngine::RectTransform>;
            inst fn get_scrollSensitivity() -> f32;
            inst fn get_vScrollingNeeded() -> bool;
            inst fn get_velocity() -> crate::UnityEngine::Vector2;
            inst fn get_vertical() -> bool;
            inst fn get_verticalNormalizedPosition() -> f32;
            inst fn get_verticalScrollbar() -> __il::Gc<crate::UnityEngine::UI::Scrollbar>;
            inst fn get_verticalScrollbarSpacing() -> f32;
            inst fn get_verticalScrollbarVisibility() -> crate::UnityEngine::UI::ScrollRect_ScrollbarVisibility;
            inst fn get_viewRect() -> __il::Gc<crate::UnityEngine::RectTransform>;
            inst fn get_viewport() -> __il::Gc<crate::UnityEngine::RectTransform>;
            inst fn set_content(value: __il::Gc<crate::UnityEngine::RectTransform>);
            inst fn set_decelerationRate(value: f32);
            inst fn set_elasticity(value: f32);
            inst fn set_horizontal(value: bool);
            inst fn set_horizontalNormalizedPosition(value: f32);
            inst fn set_horizontalScrollbar(value: __il::Gc<crate::UnityEngine::UI::Scrollbar>);
            inst fn set_horizontalScrollbarSpacing(value: f32);
            inst fn set_horizontalScrollbarVisibility(value: crate::UnityEngine::UI::ScrollRect_ScrollbarVisibility);
            inst fn set_inertia(value: bool);
            inst fn set_movementType(value: crate::UnityEngine::UI::ScrollRect_MovementType);
            inst fn set_normalizedPosition(value: crate::UnityEngine::Vector2);
            inst fn set_onValueChanged(value: __il::Gc<crate::UnityEngine::UI::ScrollRect_ScrollRectEvent>);
            inst fn set_scrollSensitivity(value: f32);
            inst fn set_velocity(value: crate::UnityEngine::Vector2);
            inst fn set_vertical(value: bool);
            inst fn set_verticalNormalizedPosition(value: f32);
            inst fn set_verticalScrollbar(value: __il::Gc<crate::UnityEngine::UI::Scrollbar>);
            inst fn set_verticalScrollbarSpacing(value: f32);
            inst fn set_verticalScrollbarVisibility(value: crate::UnityEngine::UI::ScrollRect_ScrollbarVisibility);
            inst fn set_viewport(value: __il::Gc<crate::UnityEngine::RectTransform>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+ScrollRect+MovementType")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "ScrollRect/MovementType")]
    enum ScrollRect_MovementType: i32 {
        Clamped = 2i32,
        Elastic = 1i32,
        Unrestricted = 0i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+ScrollRect+ScrollRectEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "ScrollRect/ScrollRectEvent", feature = "UnityEngine+UI+ScrollRect+ScrollRectEvent")]
    class ScrollRect_ScrollRectEvent: crate::UnityEngine::Events::UnityEvent_1<crate::UnityEngine::Vector2> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+ScrollRect+ScrollbarVisibility")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "ScrollRect/ScrollbarVisibility")]
    enum ScrollRect_ScrollbarVisibility: i32 {
        AutoHide = 1i32,
        AutoHideAndExpandViewport = 2i32,
        Permanent = 0i32,
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ScrollView")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ScrollView", feature = "UnityEngine+UIElements+ScrollView")]
    class ScrollView: crate::UnityEngine::UIElements::VisualElement {
        fields {
            pub m_DeferredScrollToElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_DeferredScrollTo: __il::Gc<crate::UnityEngine::UIElements::IVisualElementScheduledItem>,
            pub m_LastDeferredScrollOffset: crate::UnityEngine::Vector2,
            pub m_DeferredScrollToAttempts: i32,
            pub m_FirstLayoutPass: i32,
            pub m_HorizontalScrollerVisibility: crate::UnityEngine::UIElements::ScrollerVisibility,
            pub m_VerticalScrollerVisibility: crate::UnityEngine::UIElements::ScrollerVisibility,
            pub m_ElasticAnimationIntervalMs: i64,
            pub m_AttachedRootVisualContainer: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_SingleLineHeight: f32,
            pub m_SingleLineHeightDirtyFlag: bool,
            pub m_MouseWheelScrollSizeIsInline: bool,
            pub m_ScrollOffset: crate::UnityEngine::Vector2,
            pub m_HorizontalPageSize: f32,
            pub m_VerticalPageSize: f32,
            pub m_MouseWheelScrollSize: f32,
            pub m_ScrollDecelerationRate: f32,
            pub k_ScaledPixelsPerPointMultiplier: f32,
            pub k_TouchScrollInertiaBaseTimeInterval: f32,
            pub m_Elasticity: f32,
            pub m_TouchScrollBehavior: crate::UnityEngine::UIElements::ScrollView_TouchScrollBehavior,
            pub m_NestedInteractionKind: crate::UnityEngine::UIElements::ScrollView_NestedInteractionKind,
            pub _contentViewport_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub _horizontalScroller_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::Scroller>,
            pub _verticalScroller_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::Scroller>,
            pub m_ContentContainer: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_ContentAndVerticalScrollContainer: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub previousVerticalTouchScrollTimeStamp: f32,
            pub previousHorizontalTouchScrollTimeStamp: f32,
            pub elapsedTimeSinceLastVerticalTouchScroll: f32,
            pub elapsedTimeSinceLastHorizontalTouchScroll: f32,
            pub m_Mode: crate::UnityEngine::UIElements::ScrollViewMode,
            pub m_ScheduledLayoutPassResetItem: __il::Gc<crate::UnityEngine::UIElements::IVisualElementScheduledItem>,
            pub m_StartPosition: crate::UnityEngine::Vector2,
            pub m_PointerStartPosition: crate::UnityEngine::Vector2,
            pub m_Velocity: crate::UnityEngine::Vector2,
            pub m_SpringBackVelocity: crate::UnityEngine::Vector2,
            pub m_LowBounds: crate::UnityEngine::Vector2,
            pub m_HighBounds: crate::UnityEngine::Vector2,
            pub m_LastVelocityLerpTime: f32,
            pub m_TouchDraggingPointerId: i32,
            pub m_StartedMoving: bool,
            pub m_TouchPointerMoveAllowed: bool,
            pub m_TouchStoppedVelocity: bool,
            pub m_CapturedTarget: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_CapturedTargetPointerMoveCallback: __il::Gc<crate::UnityEngine::UIElements::EventCallback_1<__il::Gc<crate::UnityEngine::UIElements::PointerMoveEvent>>>,
            pub m_CapturedTargetPointerUpCallback: __il::Gc<crate::UnityEngine::UIElements::EventCallback_1<__il::Gc<crate::UnityEngine::UIElements::PointerUpEvent>>>,
            pub m_PostPointerUpAnimation: __il::Gc<crate::UnityEngine::UIElements::IVisualElementScheduledItem>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+ScrollView+NestedInteractionKind")]
            pub NestedInteractionKind = crate::UnityEngine::UIElements::ScrollView_NestedInteractionKind;
            #[cfg(feature = "UnityEngine+UIElements+ScrollView+TouchScrollBehavior")]
            pub TouchScrollBehavior = crate::UnityEngine::UIElements::ScrollView_TouchScrollBehavior;
            #[cfg(feature = "UnityEngine+UIElements+ScrollView+TouchScrollingResult")]
            pub TouchScrollingResult = crate::UnityEngine::UIElements::ScrollView_TouchScrollingResult;
            #[cfg(feature = "UnityEngine+UIElements+ScrollView+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::ScrollView_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+ScrollView+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::ScrollView_UxmlTraits;
        }
        methods {
            inst fn AdjustScrollers();
            inst fn ApplyScrollInertia();
            inst fn ApplyScrollTo(child: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn ApplyTouchScrolling(newScrollOffset: crate::UnityEngine::Vector2) -> bool;
            static fn ComputeElasticOffset(deltaPointer: f32, initialScrollOffset: f32, lowLimit: f32, hardLowLimit: f32, highLimit: f32, hardHighLimit: f32) -> f32;
            inst fn ComputeInitialSpringBackVelocity();
            inst fn ComputeTouchScrolling(position: crate::UnityEngine::Vector2) -> crate::UnityEngine::UIElements::ScrollView_TouchScrollingResult;
            inst fn ExecuteElasticSpringAnimation();
            inst fn GetDeltaDistance(viewMin: f32, viewMax: f32, childBoundaryMin: f32, childBoundaryMax: f32) -> f32;
            inst fn GetXDeltaOffset(child: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> f32;
            inst fn GetYDeltaOffset(child: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> f32;
            inst fn InitTouchScrolling(position: crate::UnityEngine::Vector2, pointerId: i32);
            inst fn MarkSingleLineHeightDirty();
            ctor fn New_0();
            ctor fn New_ScrollViewMode1(scrollViewMode: crate::UnityEngine::UIElements::ScrollViewMode);
            inst fn OnAttachToPanel(evt: __il::Gc<crate::UnityEngine::UIElements::AttachToPanelEvent>);
            inst fn OnDetachFromPanel(evt: __il::Gc<crate::UnityEngine::UIElements::DetachFromPanelEvent>);
            inst fn OnGeometryChanged(evt: __il::Gc<crate::UnityEngine::UIElements::GeometryChangedEvent>);
            inst fn OnHorizontalScrollDragElementChanged(evt: __il::Gc<crate::UnityEngine::UIElements::GeometryChangedEvent>);
            inst fn OnHorizontalScrollerSetValueWithoutNotify(value: f32);
            inst fn OnHorizontalSliderViewDataRestored();
            inst fn OnPointerCancel(evt: __il::Gc<crate::UnityEngine::UIElements::PointerCancelEvent>);
            inst fn OnPointerCapture(evt: __il::Gc<crate::UnityEngine::UIElements::PointerCaptureEvent>);
            inst fn OnPointerCaptureOut(evt: __il::Gc<crate::UnityEngine::UIElements::PointerCaptureOutEvent>);
            inst fn OnPointerDown(evt: __il::Gc<crate::UnityEngine::UIElements::PointerDownEvent>);
            inst fn OnPointerMove(evt: __il::Gc<crate::UnityEngine::UIElements::PointerMoveEvent>);
            inst fn OnPointerUp(evt: __il::Gc<crate::UnityEngine::UIElements::PointerUpEvent>);
            inst fn OnRootCustomStyleResolved(evt: __il::Gc<crate::UnityEngine::UIElements::CustomStyleResolvedEvent>);
            inst fn OnRootPointerUp(evt: __il::Gc<crate::UnityEngine::UIElements::PointerUpEvent>);
            inst fn OnScrollWheel(evt: __il::Gc<crate::UnityEngine::UIElements::WheelEvent>);
            inst fn OnScrollersGeometryChanged(evt: __il::Gc<crate::UnityEngine::UIElements::GeometryChangedEvent>);
            inst fn OnVerticalScrollDragElementChanged(evt: __il::Gc<crate::UnityEngine::UIElements::GeometryChangedEvent>);
            inst fn OnVerticalScrollerSetValueWithoutNotify(value: f32);
            inst fn OnVerticalSliderViewDataRestored();
            virtual(135) fn OnViewDataReady();
            inst fn PerformDeferredScrollTo();
            inst fn PostPointerUpAnimation();
            inst fn ReadSingleLineHeight();
            inst fn ReleaseScrolling(pointerId: i32, target: __il::Gc<crate::UnityEngine::UIElements::IEventHandler>) -> bool;
            inst fn ResetLayoutPass();
            inst fn ScheduleResetLayoutPass();
            inst fn ScrollTo(child: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn SetScrollOffsetWithoutNotify(value: crate::UnityEngine::Vector2);
            inst fn SetScrollViewMode(mode: crate::UnityEngine::UIElements::ScrollViewMode);
            inst fn ShouldDeferScrollTo() -> bool;
            inst fn SpringBack();
            inst fn StartDeferredScrollTo(target: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn StopDeferredScrollTo();
            inst fn UpdateContentViewTransform();
            inst fn UpdateElasticBehaviour();
            inst fn UpdateHorizontalSliderPageSize();
            inst fn UpdateScrollers(displayHorizontal: bool, displayVertical: bool);
            inst fn UpdateTouchScrollingBounds();
            inst fn UpdateVerticalSliderPageSize();
            inst fn __ctor_b__150_0(value: f32) = "<.ctor>b__150_0";
            inst fn __ctor_b__150_1(value: f32) = "<.ctor>b__150_1";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_ScrollViewMode1(scrollViewMode: crate::UnityEngine::UIElements::ScrollViewMode) = ".ctor";
            virtual(138) fn get_contentContainer() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_contentViewport() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_elasticAnimationIntervalMs() -> i64;
            inst fn get_elasticity() -> f32;
            inst fn get_hasInertia() -> bool;
            inst fn get_horizontalPageSize() -> f32;
            inst fn get_horizontalScroller() -> __il::Gc<crate::UnityEngine::UIElements::Scroller>;
            inst fn get_horizontalScrollerVisibility() -> crate::UnityEngine::UIElements::ScrollerVisibility;
            inst fn get_isHorizontalScrollDisplayed() -> bool;
            inst fn get_isVerticalScrollDisplayed() -> bool;
            inst fn get_mode() -> crate::UnityEngine::UIElements::ScrollViewMode;
            inst fn get_mouseWheelScrollSize() -> f32;
            inst fn get_needsHorizontal() -> bool;
            inst fn get_needsVertical() -> bool;
            inst fn get_nestedInteractionKind() -> crate::UnityEngine::UIElements::ScrollView_NestedInteractionKind;
            inst fn get_scrollDecelerationRate() -> f32;
            inst fn get_scrollOffset() -> crate::UnityEngine::Vector2;
            inst fn get_scrollableHeight() -> f32;
            inst fn get_scrollableWidth() -> f32;
            inst fn get_touchScrollBehavior() -> crate::UnityEngine::UIElements::ScrollView_TouchScrollBehavior;
            inst fn get_verticalPageSize() -> f32;
            inst fn get_verticalScroller() -> __il::Gc<crate::UnityEngine::UIElements::Scroller>;
            inst fn get_verticalScrollerVisibility() -> crate::UnityEngine::UIElements::ScrollerVisibility;
            inst fn set_elasticAnimationIntervalMs(value: i64);
            inst fn set_elasticity(value: f32);
            inst fn set_horizontalPageSize(value: f32);
            inst fn set_horizontalScrollerVisibility(value: crate::UnityEngine::UIElements::ScrollerVisibility);
            inst fn set_mode(value: crate::UnityEngine::UIElements::ScrollViewMode);
            inst fn set_mouseWheelScrollSize(value: f32);
            inst fn set_nestedInteractionKind(value: crate::UnityEngine::UIElements::ScrollView_NestedInteractionKind);
            inst fn set_scrollDecelerationRate(value: f32);
            inst fn set_scrollOffset(value: crate::UnityEngine::Vector2);
            inst fn set_showHorizontal(value: bool);
            inst fn set_showVertical(value: bool);
            inst fn set_touchScrollBehavior(value: crate::UnityEngine::UIElements::ScrollView_TouchScrollBehavior);
            inst fn set_verticalPageSize(value: f32);
            inst fn set_verticalScrollerVisibility(value: crate::UnityEngine::UIElements::ScrollerVisibility);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ScrollView+NestedInteractionKind")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ScrollView/NestedInteractionKind")]
    enum ScrollView_NestedInteractionKind: i32 {
        Default = 0i32,
        ForwardScrolling = 2i32,
        StopScrolling = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ScrollView+TouchScrollBehavior")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ScrollView/TouchScrollBehavior")]
    enum ScrollView_TouchScrollBehavior: i32 {
        Clamped = 2i32,
        Elastic = 1i32,
        Unrestricted = 0i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ScrollView+TouchScrollingResult")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ScrollView/TouchScrollingResult")]
    enum ScrollView_TouchScrollingResult: i32 {
        Apply = 0i32,
        Block = 2i32,
        Forward = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ScrollView+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ScrollView/UxmlFactory", feature = "UnityEngine+UIElements+ScrollView+UxmlFactory")]
    class ScrollView_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::ScrollView>, __il::Gc<crate::UnityEngine::UIElements::ScrollView_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ScrollView+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ScrollView/UxmlTraits", feature = "UnityEngine+UIElements+ScrollView+UxmlTraits")]
    class ScrollView_UxmlTraits: crate::UnityEngine::UIElements::VisualElement_UxmlTraits {
        fields {
            pub m_ScrollViewMode: __il::Gc<crate::UnityEngine::UIElements::UxmlEnumAttributeDescription_1<crate::UnityEngine::UIElements::ScrollViewMode>>,
            pub m_NestedInteractionKind: __il::Gc<crate::UnityEngine::UIElements::UxmlEnumAttributeDescription_1<crate::UnityEngine::UIElements::ScrollView_NestedInteractionKind>>,
            pub m_ShowHorizontal: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_ShowVertical: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_HorizontalScrollerVisibility: __il::Gc<crate::UnityEngine::UIElements::UxmlEnumAttributeDescription_1<crate::UnityEngine::UIElements::ScrollerVisibility>>,
            pub m_VerticalScrollerVisibility: __il::Gc<crate::UnityEngine::UIElements::UxmlEnumAttributeDescription_1<crate::UnityEngine::UIElements::ScrollerVisibility>>,
            pub m_HorizontalPageSize: __il::Gc<crate::UnityEngine::UIElements::UxmlFloatAttributeDescription>,
            pub m_VerticalPageSize: __il::Gc<crate::UnityEngine::UIElements::UxmlFloatAttributeDescription>,
            pub m_MouseWheelScrollSize: __il::Gc<crate::UnityEngine::UIElements::UxmlFloatAttributeDescription>,
            pub m_TouchScrollBehavior: __il::Gc<crate::UnityEngine::UIElements::UxmlEnumAttributeDescription_1<crate::UnityEngine::UIElements::ScrollView_TouchScrollBehavior>>,
            pub m_ScrollDecelerationRate: __il::Gc<crate::UnityEngine::UIElements::UxmlFloatAttributeDescription>,
            pub m_Elasticity: __il::Gc<crate::UnityEngine::UIElements::UxmlFloatAttributeDescription>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+Slider")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "Slider", feature = "UnityEngine+UI+Slider")]
    class Slider: crate::UnityEngine::UI::Selectable, marker = UnityObject {
        implements {
            crate::UnityEngine::EventSystems::IDragHandler,
            crate::UnityEngine::EventSystems::IEventSystemHandler,
            crate::UnityEngine::EventSystems::IInitializePotentialDragHandler,
            crate::UnityEngine::UI::ICanvasElement,
        }
        fields {
            pub m_FillRect: __il::Gc<crate::UnityEngine::RectTransform>,
            pub m_HandleRect: __il::Gc<crate::UnityEngine::RectTransform>,
            pub m_Direction: crate::UnityEngine::UI::Slider_Direction,
            pub m_MinValue: f32,
            pub m_MaxValue: f32,
            pub m_WholeNumbers: bool,
            pub m_Value: f32,
            pub m_OnValueChanged: __il::Gc<crate::UnityEngine::UI::Slider_SliderEvent>,
            pub m_FillImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub m_FillTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub m_FillContainerRect: __il::Gc<crate::UnityEngine::RectTransform>,
            pub m_HandleTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub m_HandleContainerRect: __il::Gc<crate::UnityEngine::RectTransform>,
            pub m_Offset: crate::UnityEngine::Vector2,
            pub m_Tracker: crate::UnityEngine::DrivenRectTransformTracker,
            pub m_DelayedUpdateVisuals: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+UI+Slider+Axis")]
            pub Axis = crate::UnityEngine::UI::Slider_Axis;
            #[cfg(feature = "UnityEngine+UI+Slider+Direction")]
            pub Direction = crate::UnityEngine::UI::Slider_Direction;
            #[cfg(feature = "UnityEngine+UI+Slider+SliderEvent")]
            pub SliderEvent = crate::UnityEngine::UI::Slider_SliderEvent;
        }
        methods {
            inst fn ClampValue(input: f32) -> f32;
            virtual(30) fn FindSelectableOnDown() -> __il::Gc<crate::UnityEngine::UI::Selectable>;
            virtual(27) fn FindSelectableOnLeft() -> __il::Gc<crate::UnityEngine::UI::Selectable>;
            virtual(28) fn FindSelectableOnRight() -> __il::Gc<crate::UnityEngine::UI::Selectable>;
            virtual(29) fn FindSelectableOnUp() -> __il::Gc<crate::UnityEngine::UI::Selectable>;
            virtual(51) fn GraphicUpdateComplete();
            virtual(50) fn LayoutComplete();
            inst fn MayDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>) -> bool;
            ctor fn New();
            virtual(13) fn OnDidApplyAnimationProperties();
            virtual(7) fn OnDisable();
            virtual(54) fn OnDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(5) fn OnEnable();
            virtual(55) fn OnInitializePotentialDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(31) fn OnMove(eventData: __il::Gc<crate::UnityEngine::EventSystems::AxisEventData>);
            virtual(32) fn OnPointerDown(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(10) fn OnRectTransformDimensionsChange();
            virtual(49) fn Rebuild(executing: crate::UnityEngine::UI::CanvasUpdate);
            virtual(53) fn Set(input: f32, sendCallback: bool);
            inst fn SetDirection(direction: crate::UnityEngine::UI::Slider_Direction, includeRectLayouts: bool);
            virtual(48) fn SetValueWithoutNotify(input: f32);
            inst fn UnityEngine_UI_ICanvasElement_get_transform() -> __il::Gc<crate::UnityEngine::Transform> = "UnityEngine.UI.ICanvasElement.get_transform";
            virtual(52) fn Update();
            inst fn UpdateCachedReferences();
            inst fn UpdateDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>, cam: __il::Gc<crate::UnityEngine::Camera>);
            inst fn UpdateVisuals();
            inst fn _ctor() = ".ctor";
            inst fn get_axis() -> crate::UnityEngine::UI::Slider_Axis;
            inst fn get_direction() -> crate::UnityEngine::UI::Slider_Direction;
            inst fn get_fillRect() -> __il::Gc<crate::UnityEngine::RectTransform>;
            inst fn get_handleRect() -> __il::Gc<crate::UnityEngine::RectTransform>;
            inst fn get_maxValue() -> f32;
            inst fn get_minValue() -> f32;
            inst fn get_normalizedValue() -> f32;
            inst fn get_onValueChanged() -> __il::Gc<crate::UnityEngine::UI::Slider_SliderEvent>;
            inst fn get_reverseValue() -> bool;
            inst fn get_stepSize() -> f32;
            virtual(46) fn get_value() -> f32;
            inst fn get_wholeNumbers() -> bool;
            inst fn set_direction(value: crate::UnityEngine::UI::Slider_Direction);
            inst fn set_fillRect(value: __il::Gc<crate::UnityEngine::RectTransform>);
            inst fn set_handleRect(value: __il::Gc<crate::UnityEngine::RectTransform>);
            inst fn set_maxValue(value: f32);
            inst fn set_minValue(value: f32);
            inst fn set_normalizedValue(value: f32);
            inst fn set_onValueChanged(value: __il::Gc<crate::UnityEngine::UI::Slider_SliderEvent>);
            virtual(47) fn set_value(value: f32);
            inst fn set_wholeNumbers(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+Slider+Axis")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "Slider/Axis")]
    enum Slider_Axis: i32 {
        Horizontal = 0i32,
        Vertical = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+Slider+Direction")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "Slider/Direction")]
    enum Slider_Direction: i32 {
        BottomToTop = 2i32,
        LeftToRight = 0i32,
        RightToLeft = 1i32,
        TopToBottom = 3i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+Slider+SliderEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "Slider/SliderEvent", feature = "UnityEngine+UI+Slider+SliderEvent")]
    class Slider_SliderEvent: crate::UnityEngine::Events::UnityEvent_1<f32> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}

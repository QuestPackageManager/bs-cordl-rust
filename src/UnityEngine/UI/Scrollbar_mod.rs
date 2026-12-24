use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+Scrollbar")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "Scrollbar", feature = "UnityEngine+UI+Scrollbar")]
    class Scrollbar: crate::UnityEngine::UI::Selectable, marker = UnityObject {
        implements {
            crate::UnityEngine::EventSystems::IBeginDragHandler,
            crate::UnityEngine::EventSystems::IDragHandler,
            crate::UnityEngine::EventSystems::IEventSystemHandler,
            crate::UnityEngine::EventSystems::IInitializePotentialDragHandler,
            crate::UnityEngine::UI::ICanvasElement,
        }
        fields {
            pub m_HandleRect: __il::Gc<crate::UnityEngine::RectTransform>,
            pub m_Direction: crate::UnityEngine::UI::Scrollbar_Direction,
            pub m_Value: f32,
            pub m_Size: f32,
            pub m_NumberOfSteps: i32,
            pub m_OnValueChanged: __il::Gc<crate::UnityEngine::UI::Scrollbar_ScrollEvent>,
            pub m_ContainerRect: __il::Gc<crate::UnityEngine::RectTransform>,
            pub m_Offset: crate::UnityEngine::Vector2,
            pub m_Tracker: crate::UnityEngine::DrivenRectTransformTracker,
            pub m_PointerDownRepeat: __il::Gc<crate::UnityEngine::Coroutine>,
            pub isPointerDownAndNotDragging: bool,
            pub m_DelayedUpdateVisuals: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+UI+Scrollbar+Axis")]
            pub Axis = crate::UnityEngine::UI::Scrollbar_Axis;
            #[cfg(feature = "UnityEngine+UI+Scrollbar+Direction")]
            pub Direction = crate::UnityEngine::UI::Scrollbar_Direction;
            #[cfg(feature = "UnityEngine+UI+Scrollbar+ScrollEvent")]
            pub ScrollEvent = crate::UnityEngine::UI::Scrollbar_ScrollEvent;
        }
        methods {
            inst fn ClickRepeat_PointerEventData0(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>) -> __il::Gc<crate::System::Collections::IEnumerator> = "ClickRepeat";
            inst fn ClickRepeat_Vector2_Camera1(screenPosition: crate::UnityEngine::Vector2, camera: __il::Gc<crate::UnityEngine::Camera>) -> __il::Gc<crate::System::Collections::IEnumerator> = "ClickRepeat";
            inst fn DoUpdateDrag(handleCorner: crate::UnityEngine::Vector2, remainingSize: f32);
            virtual(30) fn FindSelectableOnDown() -> __il::Gc<crate::UnityEngine::UI::Selectable>;
            virtual(27) fn FindSelectableOnLeft() -> __il::Gc<crate::UnityEngine::UI::Selectable>;
            virtual(28) fn FindSelectableOnRight() -> __il::Gc<crate::UnityEngine::UI::Selectable>;
            virtual(29) fn FindSelectableOnUp() -> __il::Gc<crate::UnityEngine::UI::Selectable>;
            virtual(50) fn GraphicUpdateComplete();
            virtual(49) fn LayoutComplete();
            inst fn MayDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>) -> bool;
            ctor fn New();
            virtual(52) fn OnBeginDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(7) fn OnDisable();
            virtual(53) fn OnDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(5) fn OnEnable();
            virtual(54) fn OnInitializePotentialDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(31) fn OnMove(eventData: __il::Gc<crate::UnityEngine::EventSystems::AxisEventData>);
            virtual(32) fn OnPointerDown(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(33) fn OnPointerUp(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(10) fn OnRectTransformDimensionsChange();
            virtual(48) fn Rebuild(executing: crate::UnityEngine::UI::CanvasUpdate);
            inst fn Set(input: f32, sendCallback: bool);
            inst fn SetDirection(direction: crate::UnityEngine::UI::Scrollbar_Direction, includeRectLayouts: bool);
            virtual(47) fn SetValueWithoutNotify(input: f32);
            inst fn UnityEngine_UI_ICanvasElement_get_transform() -> __il::Gc<crate::UnityEngine::Transform> = "UnityEngine.UI.ICanvasElement.get_transform";
            virtual(51) fn Update();
            inst fn UpdateCachedReferences();
            inst fn UpdateDrag_PointerEventData0(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>) = "UpdateDrag";
            inst fn UpdateDrag_RectTransform_Vector2_Camera1(containerRect: __il::Gc<crate::UnityEngine::RectTransform>, position: crate::UnityEngine::Vector2, camera: __il::Gc<crate::UnityEngine::Camera>) = "UpdateDrag";
            inst fn UpdateVisuals();
            inst fn _ctor() = ".ctor";
            inst fn get_axis() -> crate::UnityEngine::UI::Scrollbar_Axis;
            inst fn get_direction() -> crate::UnityEngine::UI::Scrollbar_Direction;
            inst fn get_handleRect() -> __il::Gc<crate::UnityEngine::RectTransform>;
            inst fn get_numberOfSteps() -> i32;
            inst fn get_onValueChanged() -> __il::Gc<crate::UnityEngine::UI::Scrollbar_ScrollEvent>;
            inst fn get_reverseValue() -> bool;
            inst fn get_size() -> f32;
            inst fn get_stepSize() -> f32;
            inst fn get_value() -> f32;
            inst fn set_direction(value: crate::UnityEngine::UI::Scrollbar_Direction);
            inst fn set_handleRect(value: __il::Gc<crate::UnityEngine::RectTransform>);
            inst fn set_numberOfSteps(value: i32);
            inst fn set_onValueChanged(value: __il::Gc<crate::UnityEngine::UI::Scrollbar_ScrollEvent>);
            inst fn set_size(value: f32);
            inst fn set_value(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+Scrollbar+Axis")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "Scrollbar/Axis")]
    enum Scrollbar_Axis: i32 {
        Horizontal = 0i32,
        Vertical = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+Scrollbar+Direction")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "Scrollbar/Direction")]
    enum Scrollbar_Direction: i32 {
        BottomToTop = 2i32,
        LeftToRight = 0i32,
        RightToLeft = 1i32,
        TopToBottom = 3i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+Scrollbar+ScrollEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "Scrollbar/ScrollEvent", feature = "UnityEngine+UI+Scrollbar+ScrollEvent")]
    class Scrollbar_ScrollEvent: crate::UnityEngine::Events::UnityEvent_1<f32> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}

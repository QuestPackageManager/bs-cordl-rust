use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+Slider2D")]
cordl_type! {
    #[il2cpp("HMUI", "Slider2D", feature = "HMUI+Slider2D")]
    class Slider2D: crate::UnityEngine::UI::Selectable, marker = UnityObject {
        implements {
            crate::UnityEngine::EventSystems::IBeginDragHandler,
            crate::UnityEngine::EventSystems::IDragHandler,
            crate::UnityEngine::EventSystems::IEventSystemHandler,
            crate::UnityEngine::EventSystems::IInitializePotentialDragHandler,
            crate::UnityEngine::UI::ICanvasElement,
        }
        fields {
            pub _handleRect: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _normalizedValue: crate::UnityEngine::Vector2,
            pub normalizedValueDidChangeEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::Slider2D>, crate::UnityEngine::Vector2>>,
            pub _containerRect: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _handleGraphic: __il::Gc<crate::UnityEngine::UI::Graphic>,
            pub _tracker: crate::UnityEngine::DrivenRectTransformTracker,
        }
        methods {
            virtual(26) fn DoStateTransition(state: crate::UnityEngine::UI::Selectable_SelectionState, instant: bool);
            virtual(49) fn GraphicUpdateComplete();
            virtual(48) fn LayoutComplete();
            inst fn MayDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>) -> bool;
            ctor fn New();
            virtual(51) fn OnBeginDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(7) fn OnDisable();
            virtual(52) fn OnDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(5) fn OnEnable();
            virtual(53) fn OnInitializePotentialDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(32) fn OnPointerDown(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(34) fn OnPointerEnter(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(10) fn OnRectTransformDimensionsChange();
            virtual(47) fn Rebuild(executing: crate::UnityEngine::UI::CanvasUpdate);
            inst fn SetNormalizedValue_Vector2_0(input: crate::UnityEngine::Vector2) = "SetNormalizedValue";
            inst fn SetNormalizedValue__cordl_bool1(input: crate::UnityEngine::Vector2, sendCallback: bool) = "SetNormalizedValue";
            inst fn UnityEngine_UI_ICanvasElement_get_transform() -> __il::Gc<crate::UnityEngine::Transform> = "UnityEngine.UI.ICanvasElement.get_transform";
            inst fn UpdateCachedReferences();
            inst fn UpdateDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(50) fn UpdateVisuals();
            inst fn _ctor() = ".ctor";
            inst fn add_normalizedValueDidChangeEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::Slider2D>, crate::UnityEngine::Vector2>>);
            inst fn get_handleRect() -> __il::Gc<crate::UnityEngine::RectTransform>;
            inst fn get_normalizedValue() -> crate::UnityEngine::Vector2;
            inst fn remove_normalizedValueDidChangeEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::Slider2D>, crate::UnityEngine::Vector2>>);
            inst fn set_handleColor(value: crate::UnityEngine::Color);
            inst fn set_handleRect(value: __il::Gc<crate::UnityEngine::RectTransform>);
            inst fn set_normalizedValue(value: crate::UnityEngine::Vector2);
        }
    }
}

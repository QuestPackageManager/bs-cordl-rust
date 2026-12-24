use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+CircleSlider")]
cordl_type! {
    #[il2cpp("HMUI", "CircleSlider", feature = "HMUI+CircleSlider")]
    class CircleSlider: crate::UnityEngine::UI::Selectable, marker = UnityObject {
        implements {
            crate::UnityEngine::EventSystems::IBeginDragHandler,
            crate::UnityEngine::EventSystems::IDragHandler,
            crate::UnityEngine::EventSystems::IEventSystemHandler,
            crate::UnityEngine::EventSystems::IInitializePotentialDragHandler,
            crate::UnityEngine::UI::ICanvasElement,
        }
        fields {
            pub _handleRect: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _cursorRadius: f32,
            pub _normalizedValue: f32,
            pub normalizedValueDidChangeEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::CircleSlider>, f32>>,
            pub _containerRect: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _handleGraphic: __il::Gc<crate::UnityEngine::UI::Graphic>,
            pub _tracker: crate::UnityEngine::DrivenRectTransformTracker,
        }
        methods {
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
            virtual(10) fn OnRectTransformDimensionsChange();
            virtual(47) fn Rebuild(executing: crate::UnityEngine::UI::CanvasUpdate);
            inst fn SetNormalizedValue__cordl_bool1(input: f32, sendCallback: bool) = "SetNormalizedValue";
            inst fn SetNormalizedValue_f32_0(input: f32) = "SetNormalizedValue";
            inst fn UnityEngine_UI_ICanvasElement_get_transform() -> __il::Gc<crate::UnityEngine::Transform> = "UnityEngine.UI.ICanvasElement.get_transform";
            inst fn UpdateCachedReferences();
            inst fn UpdateDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(50) fn UpdateVisuals();
            inst fn _ctor() = ".ctor";
            inst fn add_normalizedValueDidChangeEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::CircleSlider>, f32>>);
            inst fn get_handleRect() -> __il::Gc<crate::UnityEngine::RectTransform>;
            inst fn get_normalizedValue() -> f32;
            inst fn remove_normalizedValueDidChangeEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::CircleSlider>, f32>>);
            inst fn set_handleColor(value: crate::UnityEngine::Color);
            inst fn set_handleRect(value: __il::Gc<crate::UnityEngine::RectTransform>);
            inst fn set_normalizedValue(value: f32);
        }
    }
}

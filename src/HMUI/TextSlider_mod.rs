use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+TextSlider")]
cordl_type! {
    #[il2cpp("HMUI", "TextSlider", feature = "HMUI+TextSlider")]
    class TextSlider: crate::UnityEngine::UI::Selectable, marker = UnityObject {
        implements {
            crate::UnityEngine::EventSystems::IBeginDragHandler,
            crate::UnityEngine::EventSystems::IDragHandler,
            crate::UnityEngine::EventSystems::IEventSystemHandler,
            crate::UnityEngine::EventSystems::IInitializePotentialDragHandler,
            crate::UnityEngine::UI::ICanvasElement,
        }
        fields {
            pub _valueText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _handleRect: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _enableDragging: bool,
            pub _handleSize: f32,
            pub _valueSize: f32,
            pub _separatorSize: f32,
            pub _numberOfSteps: i32,
            pub _normalizedValue: f32,
            pub normalizedValueDidChangeEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::TextSlider>, f32>>,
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
            inst fn Refresh();
            inst fn SetNormalizedValue__cordl_bool1(input: f32, sendCallback: bool) = "SetNormalizedValue";
            inst fn SetNormalizedValue_f32_0(input: f32) = "SetNormalizedValue";
            virtual(54) fn TextForNormalizedValue(normalizedValue: f32) -> __il::Gc<__il::Il2CppString>;
            inst fn UnityEngine_UI_ICanvasElement_get_transform() -> __il::Gc<crate::UnityEngine::Transform> = "UnityEngine.UI.ICanvasElement.get_transform";
            inst fn UpdateCachedReferences();
            inst fn UpdateDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(50) fn UpdateVisuals();
            inst fn _ctor() = ".ctor";
            inst fn add_normalizedValueDidChangeEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::TextSlider>, f32>>);
            inst fn get_handleRect() -> __il::Gc<crate::UnityEngine::RectTransform>;
            inst fn get_handleSize() -> f32;
            inst fn get_normalizedValue() -> f32;
            inst fn get_numberOfSteps() -> i32;
            inst fn get_separatorSize() -> f32;
            inst fn get_valueSize() -> f32;
            inst fn remove_normalizedValueDidChangeEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::TextSlider>, f32>>);
            inst fn set_handleColor(value: crate::UnityEngine::Color);
            inst fn set_handleRect(value: __il::Gc<crate::UnityEngine::RectTransform>);
            inst fn set_handleSize(value: f32);
            inst fn set_normalizedValue(value: f32);
            inst fn set_numberOfSteps(value: i32);
            inst fn set_separatorSize(value: f32);
            inst fn set_valueSize(value: f32);
            inst fn set_valueTextColor(value: crate::UnityEngine::Color);
        }
    }
}

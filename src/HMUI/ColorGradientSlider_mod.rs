use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+ColorGradientSlider")]
cordl_type! {
    #[il2cpp("HMUI", "ColorGradientSlider", feature = "HMUI+ColorGradientSlider")]
    class ColorGradientSlider: crate::HMUI::TextSlider, marker = UnityObject {
        implements {
            crate::UnityEngine::EventSystems::IEventSystemHandler,
            crate::UnityEngine::EventSystems::IPointerUpHandler,
        }
        fields {
            pub _textPrefix: __il::Gc<__il::Il2CppString>,
            pub _color0: crate::UnityEngine::Color,
            pub _color1: crate::UnityEngine::Color,
            pub _gradientImages: __il::Gc<__il::Il2CppArray<__il::Gc<crate::HMUI::ImageViewBase>>>,
            pub _darkColor: crate::UnityEngine::Color,
            pub _lightColor: crate::UnityEngine::Color,
            pub colorDidChangeEvent: __il::Gc<crate::System::Action_3<__il::Gc<crate::HMUI::ColorGradientSlider>, crate::UnityEngine::Color, crate::GlobalNamespace::ColorChangeUIEventType>>,
        }
        methods {
            virtual(4) fn Awake();
            inst fn HandleNormalizedValueDidChange(slider: __il::Gc<crate::HMUI::TextSlider>, normalizedValue: f32);
            ctor fn New();
            virtual(8) fn OnDestroy();
            virtual(33) fn OnPointerUp(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn SetColors(color0: crate::UnityEngine::Color, color1: crate::UnityEngine::Color);
            virtual(54) fn TextForNormalizedValue(normalizedValue: f32) -> __il::Gc<__il::Il2CppString>;
            virtual(50) fn UpdateVisuals();
            inst fn _ctor() = ".ctor";
            inst fn add_colorDidChangeEvent(value: __il::Gc<crate::System::Action_3<__il::Gc<crate::HMUI::ColorGradientSlider>, crate::UnityEngine::Color, crate::GlobalNamespace::ColorChangeUIEventType>>);
            inst fn remove_colorDidChangeEvent(value: __il::Gc<crate::System::Action_3<__il::Gc<crate::HMUI::ColorGradientSlider>, crate::UnityEngine::Color, crate::GlobalNamespace::ColorChangeUIEventType>>);
        }
    }
}

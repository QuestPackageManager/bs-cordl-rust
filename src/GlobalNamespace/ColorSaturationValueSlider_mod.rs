use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ColorSaturationValueSlider")]
cordl_type! {
    #[il2cpp("", "ColorSaturationValueSlider", feature = "ColorSaturationValueSlider")]
    class ColorSaturationValueSlider: crate::HMUI::Slider2D, fields_at = 0x12c, marker = UnityObject {
        implements {
            crate::UnityEngine::EventSystems::IEventSystemHandler,
            crate::UnityEngine::EventSystems::IPointerUpHandler,
        }
        fields {
            pub _hue: f32,
            pub _graphics: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UI::Graphic>>>,
            pub _darkColor: crate::UnityEngine::Color,
            pub _lightColor: crate::UnityEngine::Color,
            pub colorSaturationOrValueDidChangeEvent: __il::Gc<crate::System::Action_3<__il::Gc<crate::GlobalNamespace::ColorSaturationValueSlider>, crate::UnityEngine::Vector2, crate::GlobalNamespace::ColorChangeUIEventType>>,
        }
        methods {
            virtual(4) fn Awake();
            inst fn HandleNormalizedValueDidChange(slider: __il::Gc<crate::HMUI::Slider2D>, normalizedValue: crate::UnityEngine::Vector2);
            ctor fn New();
            virtual(8) fn OnDestroy();
            virtual(33) fn OnPointerUp(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn SetHue(hue: f32);
            virtual(50) fn UpdateVisuals();
            inst fn _ctor() = ".ctor";
            inst fn add_colorSaturationOrValueDidChangeEvent(value: __il::Gc<crate::System::Action_3<__il::Gc<crate::GlobalNamespace::ColorSaturationValueSlider>, crate::UnityEngine::Vector2, crate::GlobalNamespace::ColorChangeUIEventType>>);
            inst fn remove_colorSaturationOrValueDidChangeEvent(value: __il::Gc<crate::System::Action_3<__il::Gc<crate::GlobalNamespace::ColorSaturationValueSlider>, crate::UnityEngine::Vector2, crate::GlobalNamespace::ColorChangeUIEventType>>);
        }
    }
}

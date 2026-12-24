use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ColorHueSlider")]
cordl_type! {
    #[il2cpp("", "ColorHueSlider", feature = "ColorHueSlider")]
    class ColorHueSlider: crate::HMUI::CircleSlider, fields_at = 0x12c, marker = UnityObject {
        implements {
            crate::UnityEngine::EventSystems::IEventSystemHandler,
            crate::UnityEngine::EventSystems::IPointerUpHandler,
        }
        fields {
            pub _darkColor: crate::UnityEngine::Color,
            pub _lightColor: crate::UnityEngine::Color,
            pub colorHueDidChangeEvent: __il::Gc<crate::System::Action_3<__il::Gc<crate::GlobalNamespace::ColorHueSlider>, f32, crate::GlobalNamespace::ColorChangeUIEventType>>,
        }
        methods {
            virtual(4) fn Awake();
            inst fn HandleNormalizedValueDidChange(slider: __il::Gc<crate::HMUI::CircleSlider>, normalizedValue: f32);
            ctor fn New();
            virtual(8) fn OnDestroy();
            virtual(33) fn OnPointerUp(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(50) fn UpdateVisuals();
            inst fn _ctor() = ".ctor";
            inst fn add_colorHueDidChangeEvent(value: __il::Gc<crate::System::Action_3<__il::Gc<crate::GlobalNamespace::ColorHueSlider>, f32, crate::GlobalNamespace::ColorChangeUIEventType>>);
            inst fn remove_colorHueDidChangeEvent(value: __il::Gc<crate::System::Action_3<__il::Gc<crate::GlobalNamespace::ColorHueSlider>, f32, crate::GlobalNamespace::ColorChangeUIEventType>>);
        }
    }
}

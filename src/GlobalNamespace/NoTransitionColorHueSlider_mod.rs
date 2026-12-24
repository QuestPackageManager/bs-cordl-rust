use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoTransitionColorHueSlider")]
cordl_type! {
    #[il2cpp("", "NoTransitionColorHueSlider", feature = "NoTransitionColorHueSlider")]
    class NoTransitionColorHueSlider: crate::HMUI::NoTransitionCircleSlider, fields_at = 0x13c, marker = UnityObject {
        fields {
            pub _darkColor: crate::UnityEngine::Color,
            pub _lightColor: crate::UnityEngine::Color,
            pub colorHueDidChangeEvent: __il::Gc<crate::System::Action_3<__il::Gc<crate::GlobalNamespace::NoTransitionColorHueSlider>, f32, crate::GlobalNamespace::ColorChangeUIEventType>>,
        }
        methods {
            virtual(4) fn Awake();
            inst fn HandleNormalizedValueDidChange(slider: __il::Gc<crate::HMUI::CircleSlider>, normalizedValue: f32);
            ctor fn New();
            virtual(8) fn OnDestroy();
            virtual(33) fn OnPointerUp(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(50) fn UpdateVisuals();
            inst fn _ctor() = ".ctor";
            inst fn add_colorHueDidChangeEvent(value: __il::Gc<crate::System::Action_3<__il::Gc<crate::GlobalNamespace::NoTransitionColorHueSlider>, f32, crate::GlobalNamespace::ColorChangeUIEventType>>);
            inst fn remove_colorHueDidChangeEvent(value: __il::Gc<crate::System::Action_3<__il::Gc<crate::GlobalNamespace::NoTransitionColorHueSlider>, f32, crate::GlobalNamespace::ColorChangeUIEventType>>);
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HSVPanelController")]
cordl_type! {
    #[il2cpp("", "HSVPanelController", feature = "HSVPanelController")]
    class HSVPanelController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _colorSaturationValueSlider: __il::Gc<crate::GlobalNamespace::ColorSaturationValueSlider>,
            pub _colorHueSlider: __il::Gc<crate::GlobalNamespace::ColorHueSlider>,
            pub colorDidChangeEvent: __il::Gc<crate::System::Action_2<crate::UnityEngine::Color, crate::GlobalNamespace::ColorChangeUIEventType>>,
            pub _hsvColor: crate::UnityEngine::Vector3,
        }
        methods {
            inst fn Awake();
            inst fn HandleColorHueDidChange(slider: __il::Gc<crate::GlobalNamespace::ColorHueSlider>, hue: f32, colorChangeUIEventType: crate::GlobalNamespace::ColorChangeUIEventType);
            inst fn HandleColorSaturationOrValueDidChange(slider: __il::Gc<crate::GlobalNamespace::ColorSaturationValueSlider>, colorSaturationAndValue: crate::UnityEngine::Vector2, colorChangeUIEventType: crate::GlobalNamespace::ColorChangeUIEventType);
            ctor fn New();
            inst fn OnDestroy();
            inst fn RefreshSlidersColors();
            inst fn RefreshSlidersValues();
            inst fn _ctor() = ".ctor";
            inst fn add_colorDidChangeEvent(value: __il::Gc<crate::System::Action_2<crate::UnityEngine::Color, crate::GlobalNamespace::ColorChangeUIEventType>>);
            inst fn get_color() -> crate::UnityEngine::Color;
            inst fn remove_colorDidChangeEvent(value: __il::Gc<crate::System::Action_2<crate::UnityEngine::Color, crate::GlobalNamespace::ColorChangeUIEventType>>);
            inst fn set_color(value: crate::UnityEngine::Color);
        }
    }
}

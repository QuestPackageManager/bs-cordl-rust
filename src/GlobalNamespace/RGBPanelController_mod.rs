use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RGBPanelController")]
cordl_type! {
    #[il2cpp("", "RGBPanelController", feature = "RGBPanelController")]
    class RGBPanelController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _redSlider: __il::Gc<crate::HMUI::ColorGradientSlider>,
            pub _greenSlider: __il::Gc<crate::HMUI::ColorGradientSlider>,
            pub _blueSlider: __il::Gc<crate::HMUI::ColorGradientSlider>,
            pub colorDidChangeEvent: __il::Gc<crate::System::Action_2<crate::UnityEngine::Color, crate::GlobalNamespace::ColorChangeUIEventType>>,
            pub _color: crate::UnityEngine::Color,
        }
        methods {
            inst fn Awake();
            inst fn HandleSliderColorDidChange(slider: __il::Gc<crate::HMUI::ColorGradientSlider>, color: crate::UnityEngine::Color, colorChangeUIEventType: crate::GlobalNamespace::ColorChangeUIEventType);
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

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EditColorSchemeController")]
cordl_type! {
    #[il2cpp("", "EditColorSchemeController", feature = "EditColorSchemeController")]
    class EditColorSchemeController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _colorSchemeColorsToggleGroup: __il::Gc<crate::GlobalNamespace::ColorSchemeColorsToggleGroup>,
            pub _rgbPanelController: __il::Gc<crate::GlobalNamespace::RGBPanelController>,
            pub _hsvPanelController: __il::Gc<crate::GlobalNamespace::HSVPanelController>,
            pub _previousColorPanelController: __il::Gc<crate::GlobalNamespace::PreviousColorPanelController>,
            pub _closeButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub didFinishEvent: __il::Gc<crate::System::Action>,
            pub didChangeColorSchemeEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ColorScheme>>>,
            pub _buttonBinder: __il::Gc<crate::HMUI::ButtonBinder>,
        }
        methods {
            inst fn HandleColorSchemeColorsToggleGroupSelectedColorDidChange(color: crate::UnityEngine::Color);
            inst fn HandleHSVPanelControllerColorDidChange(color: crate::UnityEngine::Color, colorChangeUIEventType: crate::GlobalNamespace::ColorChangeUIEventType);
            inst fn HandlePreviousColorPanelControllerColorWasSelected(color: crate::UnityEngine::Color);
            inst fn HandleRGBPanelControllerColorDidChange(color: crate::UnityEngine::Color, colorChangeUIEventType: crate::GlobalNamespace::ColorChangeUIEventType);
            ctor fn New();
            inst fn OnDestroy();
            inst fn SetColorScheme(colorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>);
            inst fn Start();
            inst fn _Start_b__13_0() = "<Start>b__13_0";
            inst fn _ctor() = ".ctor";
            inst fn add_didChangeColorSchemeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ColorScheme>>>);
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_didChangeColorSchemeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ColorScheme>>>);
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}

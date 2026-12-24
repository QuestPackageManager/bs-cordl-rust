use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ColorSchemeColorsToggleGroup")]
cordl_type! {
    #[il2cpp("", "ColorSchemeColorsToggleGroup", feature = "ColorSchemeColorsToggleGroup")]
    class ColorSchemeColorsToggleGroup: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _saberAColorToggleController: __il::Gc<crate::GlobalNamespace::ColorSchemeColorToggleController>,
            pub _saberBColorToggleController: __il::Gc<crate::GlobalNamespace::ColorSchemeColorToggleController>,
            pub _environmentColor0ToggleController: __il::Gc<crate::GlobalNamespace::ColorSchemeColorToggleController>,
            pub _environmentColor1ToggleController: __il::Gc<crate::GlobalNamespace::ColorSchemeColorToggleController>,
            pub _obstaclesColorToggleController: __il::Gc<crate::GlobalNamespace::ColorSchemeColorToggleController>,
            pub _environmentColor0BoostToggleController: __il::Gc<crate::GlobalNamespace::ColorSchemeColorToggleController>,
            pub _environmentColor1BoostToggleController: __il::Gc<crate::GlobalNamespace::ColorSchemeColorToggleController>,
            pub selectedColorDidChangeEvent: __il::Gc<crate::System::Action_1<crate::UnityEngine::Color>>,
            pub _toggleBinder: __il::Gc<crate::HMUI::ToggleBinder>,
            pub _selectedColorToggleController: __il::Gc<crate::GlobalNamespace::ColorSchemeColorToggleController>,
            pub _colorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>,
        }
        methods {
            inst fn Awake();
            inst fn CreateColorSchemeFromEditedColors() -> __il::Gc<crate::GlobalNamespace::ColorScheme>;
            inst fn HandleToggleWasSelected(toggleController: __il::Gc<crate::GlobalNamespace::ColorSchemeColorToggleController>, isOn: bool);
            ctor fn New();
            inst fn OnDestroy();
            inst fn SetColorScheme(colorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>);
            inst fn _Awake_b__17_0(isOn: bool) = "<Awake>b__17_0";
            inst fn _Awake_b__17_1(isOn: bool) = "<Awake>b__17_1";
            inst fn _Awake_b__17_2(isOn: bool) = "<Awake>b__17_2";
            inst fn _Awake_b__17_3(isOn: bool) = "<Awake>b__17_3";
            inst fn _Awake_b__17_4(isOn: bool) = "<Awake>b__17_4";
            inst fn _Awake_b__17_5(isOn: bool) = "<Awake>b__17_5";
            inst fn _Awake_b__17_6(isOn: bool) = "<Awake>b__17_6";
            inst fn _ctor() = ".ctor";
            inst fn add_selectedColorDidChangeEvent(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::Color>>);
            inst fn get_color() -> crate::UnityEngine::Color;
            inst fn remove_selectedColorDidChangeEvent(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::Color>>);
            inst fn set_color(value: crate::UnityEngine::Color);
        }
    }
}

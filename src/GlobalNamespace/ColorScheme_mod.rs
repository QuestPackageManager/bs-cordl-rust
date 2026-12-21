use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ColorScheme")]
cordl_type! {
    #[il2cpp("", "ColorScheme", feature = "ColorScheme")]
    class ColorScheme: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IGameplayColorScheme,
            crate::GlobalNamespace::ILightshowColorScheme,
        }
        fields {
            pub _colorSchemeId: __il::Gc<__il::Il2CppString>,
            pub _colorSchemeNameLocalizationKey: __il::Gc<__il::Il2CppString>,
            pub _useNonLocalizedName: bool,
            pub _nonLocalizedName: __il::Gc<__il::Il2CppString>,
            pub _isEditable: bool,
            pub _overrideNotes: bool,
            pub _saberAColor: crate::UnityEngine::Color,
            pub _saberBColor: crate::UnityEngine::Color,
            pub _obstaclesColor: crate::UnityEngine::Color,
            pub _overrideLights: bool,
            pub _environmentColor0: crate::UnityEngine::Color,
            pub _environmentColor1: crate::UnityEngine::Color,
            pub _environmentColorW: crate::UnityEngine::Color,
            pub _supportsEnvironmentColorBoost: bool,
            pub _environmentColor0Boost: crate::UnityEngine::Color,
            pub _environmentColor1Boost: crate::UnityEngine::Color,
            pub _environmentColorWBoost: crate::UnityEngine::Color,
        }
        methods {
            ctor fn New_0();
            ctor fn New_ColorSchemeSO4(colorScheme: __il::Gc<crate::GlobalNamespace::ColorSchemeSO>);
            ctor fn New_ColorScheme_ColorSchemeSO3(colorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>, environmentColorScheme: __il::Gc<crate::GlobalNamespace::ColorSchemeSO>);
            ctor fn New_ColorScheme_Color_Color5(colorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>, environmentColorW: crate::UnityEngine::Color, environmentColorWBoost: crate::UnityEngine::Color);
            ctor fn New_ColorScheme__cordl_bool_Color_Color__cordl_bool_Color_Color_Color__cordl_bool_Color_Color_Color_Color2(colorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>, overrideNotes: bool, saberAColor: crate::UnityEngine::Color, saberBColor: crate::UnityEngine::Color, overrideLights: bool, environmentColor0: crate::UnityEngine::Color, environmentColor1: crate::UnityEngine::Color, environmentColorW: crate::UnityEngine::Color, supportsEnvironmentColorBoost: bool, environmentColor0Boost: crate::UnityEngine::Color, environmentColor1Boost: crate::UnityEngine::Color, environmentColorWBoost: crate::UnityEngine::Color, obstaclesColor: crate::UnityEngine::Color);
            ctor fn New_Il2CppString_Il2CppString__cordl_bool_Il2CppString__cordl_bool__cordl_bool_Color_Color__cordl_bool_Color_Color_Color__cordl_bool_Color_Color_Color_Color1(colorSchemeId: __il::Gc<__il::Il2CppString>, colorSchemeNameLocalizationKey: __il::Gc<__il::Il2CppString>, useNonLocalizedName: bool, nonLocalizedName: __il::Gc<__il::Il2CppString>, isEditable: bool, overrideNotes: bool, saberAColor: crate::UnityEngine::Color, saberBColor: crate::UnityEngine::Color, overrideLights: bool, environmentColor0: crate::UnityEngine::Color, environmentColor1: crate::UnityEngine::Color, environmentColorW: crate::UnityEngine::Color, supportsEnvironmentColorBoost: bool, environmentColor0Boost: crate::UnityEngine::Color, environmentColor1Boost: crate::UnityEngine::Color, environmentColorWBoost: crate::UnityEngine::Color, obstaclesColor: crate::UnityEngine::Color);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_ColorSchemeSO4(colorScheme: __il::Gc<crate::GlobalNamespace::ColorSchemeSO>) = ".ctor";
            inst fn _ctor_ColorScheme_ColorSchemeSO3(colorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>, environmentColorScheme: __il::Gc<crate::GlobalNamespace::ColorSchemeSO>) = ".ctor";
            inst fn _ctor_ColorScheme_Color_Color5(colorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>, environmentColorW: crate::UnityEngine::Color, environmentColorWBoost: crate::UnityEngine::Color) = ".ctor";
            inst fn _ctor_ColorScheme__cordl_bool_Color_Color__cordl_bool_Color_Color_Color__cordl_bool_Color_Color_Color_Color2(colorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>, overrideNotes: bool, saberAColor: crate::UnityEngine::Color, saberBColor: crate::UnityEngine::Color, overrideLights: bool, environmentColor0: crate::UnityEngine::Color, environmentColor1: crate::UnityEngine::Color, environmentColorW: crate::UnityEngine::Color, supportsEnvironmentColorBoost: bool, environmentColor0Boost: crate::UnityEngine::Color, environmentColor1Boost: crate::UnityEngine::Color, environmentColorWBoost: crate::UnityEngine::Color, obstaclesColor: crate::UnityEngine::Color) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString__cordl_bool_Il2CppString__cordl_bool__cordl_bool_Color_Color__cordl_bool_Color_Color_Color__cordl_bool_Color_Color_Color_Color1(colorSchemeId: __il::Gc<__il::Il2CppString>, colorSchemeNameLocalizationKey: __il::Gc<__il::Il2CppString>, useNonLocalizedName: bool, nonLocalizedName: __il::Gc<__il::Il2CppString>, isEditable: bool, overrideNotes: bool, saberAColor: crate::UnityEngine::Color, saberBColor: crate::UnityEngine::Color, overrideLights: bool, environmentColor0: crate::UnityEngine::Color, environmentColor1: crate::UnityEngine::Color, environmentColorW: crate::UnityEngine::Color, supportsEnvironmentColorBoost: bool, environmentColor0Boost: crate::UnityEngine::Color, environmentColor1Boost: crate::UnityEngine::Color, environmentColorWBoost: crate::UnityEngine::Color, obstaclesColor: crate::UnityEngine::Color) = ".ctor";
            inst fn get_colorSchemeId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_colorSchemeNameLocalizationKey() -> __il::Gc<__il::Il2CppString>;
            inst fn get_environmentColor0() -> crate::UnityEngine::Color;
            inst fn get_environmentColor0Boost() -> crate::UnityEngine::Color;
            inst fn get_environmentColor1() -> crate::UnityEngine::Color;
            inst fn get_environmentColor1Boost() -> crate::UnityEngine::Color;
            inst fn get_environmentColorW() -> crate::UnityEngine::Color;
            inst fn get_environmentColorWBoost() -> crate::UnityEngine::Color;
            inst fn get_isEditable() -> bool;
            inst fn get_nonLocalizedName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_obstaclesColor() -> crate::UnityEngine::Color;
            inst fn get_overrideLights() -> bool;
            inst fn get_overrideNotes() -> bool;
            inst fn get_saberAColor() -> crate::UnityEngine::Color;
            inst fn get_saberBColor() -> crate::UnityEngine::Color;
            inst fn get_supportsEnvironmentColorBoost() -> bool;
            inst fn get_useNonLocalizedName() -> bool;
        }
    }
}

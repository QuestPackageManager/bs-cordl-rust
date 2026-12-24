use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomPrePassBackgroundColorsGradientFromColorSchemeColors")]
cordl_type! {
    #[il2cpp("", "BloomPrePassBackgroundColorsGradientFromColorSchemeColors", feature = "BloomPrePassBackgroundColorsGradientFromColorSchemeColors")]
    class BloomPrePassBackgroundColorsGradientFromColorSchemeColors: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _bloomPrePassBackgroundColorsGradient: __il::Gc<crate::GlobalNamespace::BloomPrePassBackgroundColorsGradient>,
            pub _elements: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BloomPrePassBackgroundColorsGradientFromColorSchemeColors_Element>>>,
            pub _colorProvider: __il::Gc<crate::GlobalNamespace::IEnvironmentColorProvider>,
        }
        types {
            #[cfg(feature = "BloomPrePassBackgroundColorsGradientFromColorSchemeColors+Element")]
            pub Element = crate::GlobalNamespace::BloomPrePassBackgroundColorsGradientFromColorSchemeColors_Element;
            #[cfg(feature = "BloomPrePassBackgroundColorsGradientFromColorSchemeColors+EnvironmentColor")]
            pub EnvironmentColor = crate::GlobalNamespace::BloomPrePassBackgroundColorsGradientFromColorSchemeColors_EnvironmentColor;
        }
        methods {
            inst fn HandleColorProviderDidChangeColor();
            ctor fn New();
            inst fn OnDestroy();
            inst fn SetColorsToElements();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BloomPrePassBackgroundColorsGradientFromColorSchemeColors+Element")]
cordl_type! {
    #[il2cpp("", "BloomPrePassBackgroundColorsGradientFromColorSchemeColors/Element", feature = "BloomPrePassBackgroundColorsGradientFromColorSchemeColors+Element")]
    class BloomPrePassBackgroundColorsGradientFromColorSchemeColors_Element: __il::Il2CppObject {
        fields {
            pub loadFromColorScheme: bool,
            pub environmentColor: crate::GlobalNamespace::BloomPrePassBackgroundColorsGradientFromColorSchemeColors_EnvironmentColor,
            pub intensity: f32,
            pub color: crate::UnityEngine::Color,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_BloomPrePassBackgroundColorsGradientFromColorSchemeColors+EnvironmentColor"
)]
cordl_type! {
    #[il2cpp("", "BloomPrePassBackgroundColorsGradientFromColorSchemeColors/EnvironmentColor")]
    enum BloomPrePassBackgroundColorsGradientFromColorSchemeColors_EnvironmentColor: i32 {
        Color0 = 0i32,
        Color0Boost = 2i32,
        Color1 = 1i32,
        Color1Boost = 3i32,
    }
}

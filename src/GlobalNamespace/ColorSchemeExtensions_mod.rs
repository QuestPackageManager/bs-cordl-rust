use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ColorSchemeExtensions")]
cordl_type! {
    #[il2cpp("", "ColorSchemeExtensions", feature = "ColorSchemeExtensions")]
    class ColorSchemeExtensions: __il::Il2CppObject {
        methods {
            static fn GetColorSchemeForGameplayOverride(playerOverrideColorScheme: __il::Gc<crate::GlobalNamespace::IGameplayColorScheme>, beatmapOverrideColorScheme: __il::Gc<crate::GlobalNamespace::IGameplayColorScheme>, environmentColorScheme: __il::Gc<crate::GlobalNamespace::IGameplayColorScheme>, usingBeatmapDefaultEnvironment: bool) -> __il::Gc<crate::GlobalNamespace::IGameplayColorScheme>;
            static fn GetColorSchemeForLightshowOverride(playerOverrideColorScheme: __il::Gc<crate::GlobalNamespace::ILightshowColorScheme>, playerOverrideLightshowColors: bool, beatmapOverrideColorScheme: __il::Gc<crate::GlobalNamespace::ILightshowColorScheme>, environmentColorScheme: __il::Gc<crate::GlobalNamespace::ILightshowColorScheme>, usingBeatmapDefaultEnvironment: bool) -> __il::Gc<crate::GlobalNamespace::ILightshowColorScheme>;
            static fn ResolveColorScheme(playerOverrideColorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>, playerOverrideLightshowColors: bool, beatmapOverrideColorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>, environmentColorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>, usingBeatmapDefaultEnvironment: bool) -> __il::Gc<crate::GlobalNamespace::ColorScheme>;
        }
    }
}

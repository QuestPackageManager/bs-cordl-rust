use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ColorManager")]
cordl_type! {
    #[il2cpp("", "ColorManager", feature = "ColorManager")]
    class ColorManager: __il::Il2CppObject {
        fields {
            pub colorSchemeDidChangeEvent: __il::Gc<crate::System::Action>,
            pub _colorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>,
        }
        methods {
            inst fn ColorForSaberType(_cordl_type: crate::GlobalNamespace::SaberType) -> crate::UnityEngine::Color;
            inst fn ColorForType_ColorType1(_cordl_type: crate::GlobalNamespace::ColorType) -> crate::UnityEngine::Color = "ColorForType";
            inst fn ColorForType_EnvironmentColorType__cordl_bool0(_cordl_type: crate::GlobalNamespace::EnvironmentColorType, boost: bool) -> crate::UnityEngine::Color = "ColorForType";
            inst fn EffectsColorForSaberType(_cordl_type: crate::GlobalNamespace::SaberType) -> crate::UnityEngine::Color;
            inst fn GetObstacleEffectColor() -> crate::UnityEngine::Color;
            ctor fn New();
            inst fn SetColorScheme(colorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>);
            inst fn _ctor() = ".ctor";
            inst fn add_colorSchemeDidChangeEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_obstaclesColor() -> crate::UnityEngine::Color;
            inst fn remove_colorSchemeDidChangeEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}

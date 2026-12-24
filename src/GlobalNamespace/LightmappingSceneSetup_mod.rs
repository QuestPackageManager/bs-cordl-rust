use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightmappingSceneSetup")]
cordl_type! {
    #[il2cpp("", "LightmappingSceneSetup", feature = "LightmappingSceneSetup")]
    class LightmappingSceneSetup: crate::Zenject::MonoInstaller, marker = UnityObject {
        fields {
            pub _colorScheme: __il::Gc<crate::GlobalNamespace::ColorSchemeSO>,
            pub _gameplayCoreSceneSetupData: __il::Gc<crate::GlobalNamespace::GameplayCoreSceneSetupData>,
        }
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_colorScheme() -> __il::Gc<crate::GlobalNamespace::ColorSchemeSO>;
            inst fn set_colorScheme(value: __il::Gc<crate::GlobalNamespace::ColorSchemeSO>);
        }
    }
}

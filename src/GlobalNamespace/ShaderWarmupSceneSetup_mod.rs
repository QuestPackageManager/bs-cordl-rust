use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ShaderWarmupSceneSetup")]
cordl_type! {
    #[il2cpp("", "ShaderWarmupSceneSetup", feature = "ShaderWarmupSceneSetup")]
    class ShaderWarmupSceneSetup: crate::Zenject::MonoInstaller, marker = UnityObject {
        fields {
            pub _sharedWarmupColorScheme: __il::Gc<crate::GlobalNamespace::ColorSchemeSO>,
        }
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}

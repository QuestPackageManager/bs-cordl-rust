use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionGameplayInstaller")]
cordl_type! {
    #[il2cpp("", "MissionGameplayInstaller", feature = "MissionGameplayInstaller")]
    class MissionGameplayInstaller: crate::Zenject::MonoInstaller, marker = UnityObject {
        fields {
            pub _sceneSetupData: __il::Gc<crate::GlobalNamespace::MissionGameplaySceneSetupData>,
        }
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}

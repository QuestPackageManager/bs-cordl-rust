use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EnvironmentSceneSetup")]
cordl_type! {
    #[il2cpp("", "EnvironmentSceneSetup", feature = "EnvironmentSceneSetup")]
    class EnvironmentSceneSetup: crate::Zenject::MonoInstaller, marker = UnityObject {
        fields {
            pub _environmentsList: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>,
            pub _sceneSetupData: __il::Gc<crate::GlobalNamespace::EnvironmentSceneSetupData>,
        }
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}

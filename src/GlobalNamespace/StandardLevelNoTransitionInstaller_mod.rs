use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StandardLevelNoTransitionInstaller")]
cordl_type! {
    #[il2cpp("", "StandardLevelNoTransitionInstaller", feature = "StandardLevelNoTransitionInstaller")]
    class StandardLevelNoTransitionInstaller: crate::Zenject::NoTransitionInstaller {
        fields {
            pub _scenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupDataSO>,
            pub _standardLevelNoTransitionInstallerData: __il::Gc<crate::GlobalNamespace::StandardLevelNoTransitionInstallerData>,
            pub recordingRelativePath: __il::Gc<__il::Il2CppString>,
            pub playmodeOptions: crate::GlobalNamespace::PlaymodeOptions,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
        }
        methods {
            virtual(4) fn InstallBindings(container: __il::Gc<crate::Zenject::DiContainer>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_standardLevelNoTransitionInstallerData() -> __il::Gc<crate::GlobalNamespace::StandardLevelNoTransitionInstallerData>;
        }
    }
}

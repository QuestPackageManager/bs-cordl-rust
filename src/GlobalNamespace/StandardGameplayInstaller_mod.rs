use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StandardGameplayInstaller")]
cordl_type! {
    #[il2cpp("", "StandardGameplayInstaller", feature = "StandardGameplayInstaller")]
    class StandardGameplayInstaller: crate::Zenject::MonoInstaller, marker = UnityObject {
        fields {
            pub _standardSceneSetupData: __il::Gc<crate::GlobalNamespace::StandardGameplaySceneSetupData>,
            pub _gameplayAdditionalInformation: __il::Gc<crate::GlobalNamespace::GameplayAdditionalInformationSetupData>,
        }
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}

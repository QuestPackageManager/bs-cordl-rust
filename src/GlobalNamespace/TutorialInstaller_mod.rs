use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TutorialInstaller")]
cordl_type! {
    #[il2cpp("", "TutorialInstaller", feature = "TutorialInstaller")]
    class TutorialInstaller: crate::Zenject::MonoInstaller, marker = UnityObject {
        fields {
            pub _audioClip: __il::Gc<crate::UnityEngine::AudioClip>,
            pub _songBPM: f32,
            pub _playerHeightDetectorPrefab: __il::Gc<crate::GlobalNamespace::PlayerHeightDetector>,
            pub _effectPoolsManualInstaller: __il::Gc<crate::GlobalNamespace::EffectPoolsManualInstaller>,
            pub _sceneSetupData: __il::Gc<crate::GlobalNamespace::TutorialSceneSetupData>,
            pub _environmentSceneSetupData: __il::Gc<crate::GlobalNamespace::EnvironmentSceneSetupData>,
            pub _gameplayAdditionalInformationSetupData: __il::Gc<crate::GlobalNamespace::GameplayAdditionalInformationSetupData>,
            pub _environmentsList: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>,
        }
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}

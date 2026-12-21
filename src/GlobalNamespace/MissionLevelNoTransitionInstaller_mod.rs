use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionLevelNoTransitionInstaller")]
cordl_type! {
    #[il2cpp("", "MissionLevelNoTransitionInstaller", feature = "MissionLevelNoTransitionInstaller")]
    class MissionLevelNoTransitionInstaller: crate::Zenject::NoTransitionInstaller {
        fields {
            pub _beatmapLevelSo: __il::Gc<crate::GlobalNamespace::BeatmapLevelSO>,
            pub _beatmapCharacteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>,
            pub _beatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty,
            pub _colorScheme: __il::Gc<crate::GlobalNamespace::ColorSchemeSO>,
            pub _missionObjectives: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MissionObjective>>>,
            pub _gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>,
            pub _playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>,
            pub _backButtonText: __il::Gc<__il::Il2CppString>,
            pub _scenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::MissionLevelScenesTransitionSetupDataSO>,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
        }
        methods {
            virtual(4) fn InstallBindings(container: __il::Gc<crate::Zenject::DiContainer>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}

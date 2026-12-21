use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StandardLevelNoTransitionInstallerData")]
cordl_type! {
    #[il2cpp("", "StandardLevelNoTransitionInstallerData", feature = "StandardLevelNoTransitionInstallerData")]
    class StandardLevelNoTransitionInstallerData: crate::UnityEngine::ScriptableObject {
        fields {
            pub _beatmapLevel: __il::Gc<crate::UnityEngine::AddressableAssets::AssetReferenceT_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelSO>>>,
            pub _beatmapCharacteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>,
            pub _beatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty,
            pub _colorScheme: __il::Gc<crate::UnityEngine::AddressableAssets::AssetReferenceT_1<__il::Gc<crate::GlobalNamespace::ColorSchemeSO>>>,
            pub _environmentInfo: __il::Gc<crate::UnityEngine::AddressableAssets::AssetReferenceT_1<__il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>>>,
            pub _gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>,
            pub _playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>,
            pub _practiceSettings: __il::Gc<crate::GlobalNamespace::PracticeSettings>,
            pub _backButtonText: __il::Gc<__il::Il2CppString>,
            pub _useTestNoteCutSoundEffects: bool,
            pub _selectedBeatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevelSO>,
            pub _selectedColorScheme: __il::Gc<crate::GlobalNamespace::ColorSchemeSO>,
            pub _selectedEnvironmentInfo: __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_backButtonText() -> __il::Gc<__il::Il2CppString>;
            inst fn get_beatmapCharacteristic() -> __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>;
            inst fn get_beatmapDifficulty() -> crate::GlobalNamespace::BeatmapDifficulty;
            inst fn get_beatmapLevel() -> __il::Gc<crate::GlobalNamespace::BeatmapLevelSO>;
            inst fn get_colorScheme() -> __il::Gc<crate::GlobalNamespace::ColorSchemeSO>;
            inst fn get_environmentInfo() -> __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>;
            inst fn get_gameplayModifiers() -> __il::Gc<crate::GlobalNamespace::GameplayModifiers>;
            inst fn get_playerSpecificSettings() -> __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>;
            inst fn get_practiceSettings() -> __il::Gc<crate::GlobalNamespace::PracticeSettings>;
            inst fn get_useTestNoteCutSoundEffects() -> bool;
            inst fn set_backButtonText(value: __il::Gc<__il::Il2CppString>);
            inst fn set_beatmapCharacteristic(value: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>);
            inst fn set_beatmapDifficulty(value: crate::GlobalNamespace::BeatmapDifficulty);
            inst fn set_gameplayModifiers(value: __il::Gc<crate::GlobalNamespace::GameplayModifiers>);
            inst fn set_playerSpecificSettings(value: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>);
            inst fn set_practiceSettings(value: __il::Gc<crate::GlobalNamespace::PracticeSettings>);
            inst fn set_useTestNoteCutSoundEffects(value: bool);
        }
    }
}

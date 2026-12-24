use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SimpleLevelStarter")]
cordl_type! {
    #[il2cpp("", "SimpleLevelStarter", feature = "SimpleLevelStarter")]
    class SimpleLevelStarter: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _beatmapLevel: __il::Gc<crate::UnityEngine::AddressableAssets::AssetReferenceT_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelSO>>>,
            pub _gameplayType: crate::GlobalNamespace::GameplayType,
            pub _beatmapCharacteristic: crate::GlobalNamespace::BeatmapCharacteristic,
            pub _beatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty,
            pub _useTestNoteCutSoundEffects: bool,
            pub _overrideStrobeFilterSettingsToAllEffects: bool,
            pub _prefabBindings: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Component>>>,
            pub _forceOverrideEnvironment: bool,
            pub _button: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _menuTransitionsHelper: __il::Gc<crate::GlobalNamespace::MenuTransitionsHelper>,
            pub _gameScenesManager: __il::Gc<crate::GlobalNamespace::GameScenesManager>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>,
            pub _buttonBinder: __il::Gc<crate::HMUI::ButtonBinder>,
        }
        methods {
            inst fn Awake();
            inst fn ButtonPressed();
            inst fn HandleLevelDidFinish(standardLevelSceneSetupData: __il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupData>, levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>);
            inst fn InstallEarlyBindings(scenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::ScenesTransitionSetupData>, container: __il::Gc<crate::Zenject::DiContainer>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn StartLevel() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn _StartLevel_g__AfterSceneSwitchCallback_16_0(container: __il::Gc<crate::Zenject::DiContainer>) = "<StartLevel>g__AfterSceneSwitchCallback|16_0";
            inst fn _ctor() = ".ctor";
        }
    }
}

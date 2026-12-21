use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_WaypointsTestMenuViewController")]
cordl_type! {
    #[il2cpp("", "WaypointsTestMenuViewController", feature = "WaypointsTestMenuViewController")]
    class WaypointsTestMenuViewController: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _btsButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _cancelButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _progressText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _waypointsTestScenesTransitionSetupData: __il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupDataSO>,
            pub _previewLevels: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelSO>>>,
            pub _characteristics: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>>>,
            pub _gameScenesManager: __il::Gc<crate::GlobalNamespace::GameScenesManager>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _coroutineStarter: __il::Gc<crate::GlobalNamespace::ICoroutineStarter>,
            pub _environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>,
            pub _audioClipAsyncLoader: __il::Gc<crate::GlobalNamespace::AudioClipAsyncLoader>,
            pub _beatmapDataLoader: __il::Gc<crate::GlobalNamespace::BeatmapDataLoader>,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub _buttonBinder: __il::Gc<crate::HMUI::ButtonBinder>,
            pub _isCancelled: bool,
            pub _waitingForLevelFinish: bool,
        }
        methods {
            inst fn CheckBeatmaps() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn HandleMainGameSceneDidFinish(data: __il::Gc<crate::GlobalNamespace::StandardLevelScenesTransitionSetupDataSO>, results: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _HandleMainGameSceneDidFinish_b__19_0(container: __il::Gc<crate::Zenject::DiContainer>) = "<HandleMainGameSceneDidFinish>b__19_0";
            inst fn _Start_b__16_0() = "<Start>b__16_0";
            inst fn _Start_b__16_1() = "<Start>b__16_1";
            inst fn _ctor() = ".ctor";
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PerformanceRecorder")]
cordl_type! {
    #[il2cpp("", "PerformanceRecorder", feature = "PerformanceRecorder")]
    class PerformanceRecorder: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _ReportDescriptor_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _StartEnabled_k__BackingField: bool,
            pub _SettingsManager_k__BackingField: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub _PlayerSpecificSettings_k__BackingField: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>,
            pub _GameplayModifiers_k__BackingField: crate::GlobalNamespace::GameplayModifierMask,
            pub _RecPlayState_k__BackingField: __il::Gc<crate::BeatSaber::Automation::RecPlayBehaviourState>,
            pub _GamePause_k__BackingField: __il::Gc<crate::GlobalNamespace::IGamePause>,
            pub _SceneSetupData_k__BackingField: __il::Gc<crate::GlobalNamespace::GameplayCoreSceneSetupData>,
            pub _ObjectManager_k__BackingField: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>,
            pub _CallbackController_k__BackingField: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _TimeSync_k__BackingField: __il::Gc<crate::GlobalNamespace::AudioTimeSyncController>,
            pub _cpuTimes: __il::Gc<crate::System::Collections::Generic::List_1<f32>>,
            pub _gpuTimes: __il::Gc<crate::System::Collections::Generic::List_1<f32>>,
            pub _songTimes: __il::Gc<crate::System::Collections::Generic::List_1<f32>>,
            pub _configChecks: __il::Gc<crate::GlobalNamespace::PerformanceConfigurationChecks>,
            pub _configStats: __il::Gc<crate::GlobalNamespace::PerformanceConfigurationStats>,
            pub _beatmapItems: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>,
            pub _beatmapObjectRecorder: __il::Gc<crate::GlobalNamespace::BeatmapObjectRecorder>,
            pub _beatmapEventRecorder: __il::Gc<crate::GlobalNamespace::BeatmapEventRecorder>,
            pub _beatmapEventTweenRecorder: __il::Gc<crate::GlobalNamespace::BeatmapEventTweenRecorder>,
            pub _profilerMetrics: __il::Gc<crate::GlobalNamespace::ProfilerMetrics>,
            pub _oculusMetrics: __il::Gc<crate::GlobalNamespace::OculusMetrics>,
            pub _ovrToolMetrics: __il::Gc<crate::GlobalNamespace::OvrToolMetrics>,
        }
        consts {
            kFramesCapacity: i32 = 72000i32;
        }
        methods {
            inst fn Awake();
            inst fn ClearRecordingData();
            inst fn CollectFrameData();
            inst fn GenerateReports();
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn Update();
            static fn WriteFileReport(path: __il::Gc<__il::Il2CppString>, contents: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
            inst fn get_CallbackController() -> __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>;
            inst fn get_GamePause() -> __il::Gc<crate::GlobalNamespace::IGamePause>;
            inst fn get_GameplayModifiers() -> crate::GlobalNamespace::GameplayModifierMask;
            inst fn get_ObjectManager() -> __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>;
            inst fn get_PlayerSpecificSettings() -> __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>;
            inst fn get_RecPlayState() -> __il::Gc<crate::BeatSaber::Automation::RecPlayBehaviourState>;
            inst fn get_ReportDescriptor() -> __il::Gc<__il::Il2CppString>;
            inst fn get_SceneSetupData() -> __il::Gc<crate::GlobalNamespace::GameplayCoreSceneSetupData>;
            inst fn get_SettingsManager() -> __il::Gc<crate::GlobalNamespace::SettingsManager>;
            inst fn get_StartEnabled() -> bool;
            inst fn get_TimeSync() -> __il::Gc<crate::GlobalNamespace::AudioTimeSyncController>;
            inst fn set_CallbackController(value: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>);
            inst fn set_GamePause(value: __il::Gc<crate::GlobalNamespace::IGamePause>);
            inst fn set_GameplayModifiers(value: crate::GlobalNamespace::GameplayModifierMask);
            inst fn set_ObjectManager(value: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>);
            inst fn set_PlayerSpecificSettings(value: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>);
            inst fn set_RecPlayState(value: __il::Gc<crate::BeatSaber::Automation::RecPlayBehaviourState>);
            inst fn set_ReportDescriptor(value: __il::Gc<__il::Il2CppString>);
            inst fn set_SceneSetupData(value: __il::Gc<crate::GlobalNamespace::GameplayCoreSceneSetupData>);
            inst fn set_SettingsManager(value: __il::Gc<crate::GlobalNamespace::SettingsManager>);
            inst fn set_StartEnabled(value: bool);
            inst fn set_TimeSync(value: __il::Gc<crate::GlobalNamespace::AudioTimeSyncController>);
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LevelScenesTransitionSetupDataSO")]
cordl_type! {
    #[il2cpp("", "LevelScenesTransitionSetupDataSO", feature = "LevelScenesTransitionSetupDataSO")]
    class LevelScenesTransitionSetupDataSO: crate::GlobalNamespace::ScenesTransitionSetupDataSO {
        fields {
            pub _telemetryModel: __il::Gc<crate::Analytics::Model::TelemetryModel>,
            pub _gameplayCoreSceneSetupData_k__BackingField: __il::Gc<crate::GlobalNamespace::GameplayCoreSceneSetupData>,
            pub _gameplayAdditionalInformationSetupData_k__BackingField: __il::Gc<crate::GlobalNamespace::GameplayAdditionalInformationSetupData>,
        }
        methods {
            virtual(5) fn BeforeScenesWillBeActivated();
            virtual(6) fn BeforeScenesWillBeActivatedAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New();
            inst fn __n__0() -> __il::Gc<crate::System::Threading::Tasks::Task> = "<>n__0";
            inst fn _ctor() = ".ctor";
            inst fn get_gameplayAdditionalInformationSetupData() -> __il::Gc<crate::GlobalNamespace::GameplayAdditionalInformationSetupData>;
            inst fn get_gameplayCoreSceneSetupData() -> __il::Gc<crate::GlobalNamespace::GameplayCoreSceneSetupData>;
            inst fn get_transformedBeatmapData() -> __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>;
            inst fn set_gameplayAdditionalInformationSetupData(value: __il::Gc<crate::GlobalNamespace::GameplayAdditionalInformationSetupData>);
            inst fn set_gameplayCoreSceneSetupData(value: __il::Gc<crate::GlobalNamespace::GameplayCoreSceneSetupData>);
        }
    }
}

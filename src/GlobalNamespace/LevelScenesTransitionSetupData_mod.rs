use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LevelScenesTransitionSetupData")]
cordl_type! {
    #[il2cpp("", "LevelScenesTransitionSetupData", feature = "LevelScenesTransitionSetupData")]
    class LevelScenesTransitionSetupData: crate::GlobalNamespace::ScenesTransitionSetupData, contract = LevelScenesTransitionSetupData_Methods {
        fields {
            pub _telemetryModel: __il::Gc<crate::Analytics::Model::TelemetryModel>,
            pub _gameplayCoreSceneSetupData_k__BackingField: __il::Gc<crate::GlobalNamespace::GameplayCoreSceneSetupData>,
            pub _gameplayAdditionalInformationSetupData_k__BackingField: __il::Gc<crate::GlobalNamespace::GameplayAdditionalInformationSetupData>,
        }
        methods {
            virtual(4) fn BeforeScenesWillBeActivatedAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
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

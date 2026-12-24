use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ILevelGameplaySetupData")]
cordl_type! {
    #[il2cpp("", "ILevelGameplaySetupData", feature = "ILevelGameplaySetupData")]
    interface ILevelGameplaySetupData, contract = ILevelGameplaySetupData_Methods {
        methods {
            virtual(0) fn get_beatmapKey() -> crate::GlobalNamespace::BeatmapKey;
            virtual(1) fn get_gameplayModifiers() -> __il::Gc<crate::GlobalNamespace::GameplayModifiers>;
        }
    }
}

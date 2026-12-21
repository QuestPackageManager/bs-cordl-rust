use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerSaveDataConvertor")]
cordl_type! {
    #[il2cpp("", "PlayerSaveDataConvertor", feature = "PlayerSaveDataConvertor")]
    class PlayerSaveDataConvertor: __il::Il2CppObject {
        methods {
            static fn GetRuntimeData_PlayerSaveData_PlayerSpecificSettings_ArcVisibilityTypeSaveData2(saveData: crate::GlobalNamespace::PlayerSaveData_PlayerSpecificSettings_ArcVisibilityTypeSaveData) -> crate::GlobalNamespace::ArcVisibilityType = "GetRuntimeData";
            static fn GetRuntimeData_PlayerSaveData_PlayerSpecificSettings_EnvironmentEffectsFilterPresetSaveData0(saveData: crate::GlobalNamespace::PlayerSaveData_PlayerSpecificSettings_EnvironmentEffectsFilterPresetSaveData) -> crate::GlobalNamespace::EnvironmentEffectsFilterPreset = "GetRuntimeData";
            static fn GetRuntimeData_PlayerSaveData_PlayerSpecificSettings_NoteJumpDurationTypeSettingsSaveData1(saveData: crate::GlobalNamespace::PlayerSaveData_PlayerSpecificSettings_NoteJumpDurationTypeSettingsSaveData) -> crate::GlobalNamespace::NoteJumpDurationTypeSettings = "GetRuntimeData";
            static fn GetSaveData_ArcVisibilityType2(data: crate::GlobalNamespace::ArcVisibilityType) -> crate::GlobalNamespace::PlayerSaveData_PlayerSpecificSettings_ArcVisibilityTypeSaveData = "GetSaveData";
            static fn GetSaveData_EnvironmentEffectsFilterPreset0(data: crate::GlobalNamespace::EnvironmentEffectsFilterPreset) -> crate::GlobalNamespace::PlayerSaveData_PlayerSpecificSettings_EnvironmentEffectsFilterPresetSaveData = "GetSaveData";
            static fn GetSaveData_NoteJumpDurationTypeSettings1(data: crate::GlobalNamespace::NoteJumpDurationTypeSettings) -> crate::GlobalNamespace::PlayerSaveData_PlayerSpecificSettings_NoteJumpDurationTypeSettingsSaveData = "GetSaveData";
        }
    }
}

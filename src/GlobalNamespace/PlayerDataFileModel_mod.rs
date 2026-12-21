use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerDataFileModel")]
cordl_type! {
    #[il2cpp("", "PlayerDataFileModel", feature = "PlayerDataFileModel")]
    class PlayerDataFileModel: __il::Il2CppObject {
        fields {
            pub _playerDataFileManager: __il::Gc<crate::GlobalNamespace::PlayerDataFileManagerSO>,
            pub _fileStorage: __il::Gc<crate::GlobalNamespace::IFileStorage>,
            pub _beatmapCharacteristicCollection: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicCollection>,
            pub _colorSchemesSettings: __il::Gc<crate::GlobalNamespace::ColorSchemesSettings>,
            pub _environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>,
        }
        consts {
            kPlayerDataFileName: &'static str = "PlayerData.dat";
        }
        methods {
            inst fn ColorOverrideTypeFromSaveData(c: crate::GlobalNamespace::PlayerSaveData_ColorOverrideType) -> crate::GlobalNamespace::ColorSchemesSettings_ColorOverrideType;
            inst fn ColorOverrideTypeToSaveData(c: crate::GlobalNamespace::ColorSchemesSettings_ColorOverrideType) -> crate::GlobalNamespace::PlayerSaveData_ColorOverrideType;
            inst fn CreateDefaultOverrideEnvironmentSettings() -> __il::Gc<crate::GlobalNamespace::OverrideEnvironmentSettings>;
            inst fn CreateDefaultPlayerData() -> __il::Gc<crate::GlobalNamespace::PlayerData>;
            static fn GetBeatmapCharacteristicFromV_1_0_1LevelId(beatmapCharacteristicCollection: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicCollection>, levelId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>;
            inst fn GetEnvironmentInfoBySerializedName(environmentName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>;
            static fn GetLevelIdFromV_1_0_1LevelId(oldLevelId: __il::Gc<__il::Il2CppString>, beatmapCharacteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetPlayerSaveData(playerData: __il::Gc<crate::GlobalNamespace::PlayerData>) -> __il::Gc<crate::GlobalNamespace::PlayerSaveData>;
            static fn Init();
            inst fn Load() -> __il::Gc<crate::GlobalNamespace::PlayerData>;
            static fn LoadAsString(fileStorage: __il::Gc<crate::GlobalNamespace::IFileStorage>) -> __il::Gc<__il::Il2CppString>;
            static fn LoadAsStringAsync(fileStorage: __il::Gc<crate::GlobalNamespace::IFileStorage>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>>;
            inst fn LoadAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::PlayerData>>>;
            inst fn LoadCorrectedSongPackMask(songMaskPackBytes: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppString>;
            inst fn LoadFromCurrentVersion(playerSaveData: __il::Gc<crate::GlobalNamespace::PlayerSaveData>) -> __il::Gc<crate::GlobalNamespace::PlayerData>;
            inst fn LoadFromJSONString(jsonString: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::PlayerData>;
            inst fn LoadFromVersionV1_0_1(playerDataModelSaveData: __il::Gc<crate::GlobalNamespace::PlayerSaveDataV1_0_1>) -> __il::Gc<crate::GlobalNamespace::PlayerData>;
            inst fn LoadOrCreateFromJsonString(jsonString: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::PlayerData>;
            ctor fn New(playerDataFileManager: __il::Gc<crate::GlobalNamespace::PlayerDataFileManagerSO>, fileStorage: __il::Gc<crate::GlobalNamespace::IFileStorage>, beatmapCharacteristicCollection: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicCollection>, colorSchemesSettings: __il::Gc<crate::GlobalNamespace::ColorSchemesSettings>, environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>);
            inst fn Save(playerData: __il::Gc<crate::GlobalNamespace::PlayerData>);
            inst fn SaveAsync(playerData: __il::Gc<crate::GlobalNamespace::PlayerData>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            static fn WipePlayerDataFiles();
            inst fn _ctor(playerDataFileManager: __il::Gc<crate::GlobalNamespace::PlayerDataFileManagerSO>, fileStorage: __il::Gc<crate::GlobalNamespace::IFileStorage>, beatmapCharacteristicCollection: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicCollection>, colorSchemesSettings: __il::Gc<crate::GlobalNamespace::ColorSchemesSettings>, environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>) = ".ctor";
            static fn get_PlayerDataFileName() -> __il::Gc<__il::Il2CppString>;
            static fn set_PlayerDataFileName(value: __il::Gc<__il::Il2CppString>);
        }
    }
}

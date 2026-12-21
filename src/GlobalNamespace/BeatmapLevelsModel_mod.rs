use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapLevelsModel")]
cordl_type! {
    #[il2cpp("", "BeatmapLevelsModel", feature = "BeatmapLevelsModel")]
    class BeatmapLevelsModel: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub ostAndExtrasBeatmapLevelsRepository: __il::Gc<crate::GlobalNamespace::BeatmapLevelsRepository>,
            pub dlcBeatmapLevelsRepository: __il::Gc<crate::GlobalNamespace::BeatmapLevelsRepository>,
            pub allPacksCount: i32,
            pub levelLoader: __il::Gc<crate::GlobalNamespace::IBeatmapLevelLoader>,
            pub _packDefinitions: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::PackDefinitionSO>>>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::IPlayerDataModel>,
            pub _localizationModel: __il::Gc<crate::BGLib::Polyglot::LocalizationModel>,
            pub _entitlements: __il::Gc<crate::GlobalNamespace::BeatmapLevelsEntitlementModel>,
            pub _discontinuedLevelIds: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppString>>>,
            pub _allLoadedBeatmapLevelsRepository: __il::Gc<crate::GlobalNamespace::BeatmapLevelsRepository>,
            pub _allExistingBeatmapLevelsRepository: __il::Gc<crate::GlobalNamespace::BeatmapLevelsRepository>,
            pub newPackWasCreatedFromDefinitionEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>,
        }
        consts {
            kExplicitSongLocalizationKey: &'static str = "EXPLICIT_SONG";
        }
        methods {
            inst fn CheckBeatmapLevelDataExistsAsync(levelID: __il::Gc<__il::Il2CppString>, beatmapLevelDataVersion: crate::GlobalNamespace::BeatmapLevelDataVersion, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn ClearLoadedBeatmapLevelsCaches();
            inst fn CreateBeatmapLevelPack(pack: __il::Gc<crate::GlobalNamespace::PackDefinitionSO>, desiredSensitivityFlag: crate::GlobalNamespace::PlayerSensitivityFlag, censoredLocalizedSongName: __il::Gc<__il::Il2CppString>) -> crate::System::ValueTuple_2<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>;
            inst fn Dispose();
            inst fn FetchAndReloadDiscontinuedLevelsAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn GetAllPacks() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>;
            inst fn GetBeatmapLevel(levelId: __il::Gc<__il::Il2CppString>, ignoreCase: bool) -> __il::Gc<crate::GlobalNamespace::BeatmapLevel>;
            inst fn GetLevelPack(levelPackId: __il::Gc<__il::Il2CppString>, ignoreCase: bool) -> __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>;
            inst fn GetLevelPackForLevelId(levelId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>;
            static fn IsSensitivitySafe(desiredSensitivityFlag: crate::GlobalNamespace::PlayerSensitivityFlag, contentRating: crate::GlobalNamespace::PlayerSensitivityFlag) -> bool;
            inst fn LoadAllBeatmapLevelPacks();
            inst fn LoadBeatmapLevelDataAsync(levelID: __il::Gc<__il::Il2CppString>, beatmapLevelDataVersion: crate::GlobalNamespace::BeatmapLevelDataVersion, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::LoadBeatmapLevelDataResult>>;
            ctor fn New(entitlementChecker: __il::Gc<crate::GlobalNamespace::BeatmapLevelsEntitlementModel>, beatmapLevelLoader: __il::Gc<crate::GlobalNamespace::IBeatmapLevelLoader>, playerDataModel: __il::Gc<crate::GlobalNamespace::IPlayerDataModel>, localizationModel: __il::Gc<crate::BGLib::Polyglot::LocalizationModel>, packDefinitions: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::PackDefinitionSO>>>);
            inst fn ReloadAllBeatmapLevelPacks();
            inst fn ReloadCustomLevelPackCollectionAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelsRepository>>>;
            inst fn SelectPacks(include: crate::GlobalNamespace::PackDefinitionSO_Tags, exclude: crate::GlobalNamespace::PackDefinitionSO_Tags) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::PackDefinitionSO>>>;
            inst fn SetDiscontinuedLevelIdsAndReload(discontinuedLevelIds: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>);
            inst fn _ctor(entitlementChecker: __il::Gc<crate::GlobalNamespace::BeatmapLevelsEntitlementModel>, beatmapLevelLoader: __il::Gc<crate::GlobalNamespace::IBeatmapLevelLoader>, playerDataModel: __il::Gc<crate::GlobalNamespace::IPlayerDataModel>, localizationModel: __il::Gc<crate::BGLib::Polyglot::LocalizationModel>, packDefinitions: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::PackDefinitionSO>>>) = ".ctor";
            inst fn add_newPackWasCreatedFromDefinitionEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>);
            inst fn get_entitlements() -> __il::Gc<crate::GlobalNamespace::IEntitlementModel>;
            inst fn get_packDefinitions() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::PackDefinitionSO>>>;
            inst fn remove_newPackWasCreatedFromDefinitionEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>);
        }
    }
}

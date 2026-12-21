use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SteamLevelProductCollectionModel")]
cordl_type! {
    #[il2cpp("", "SteamLevelProductCollectionModel", feature = "SteamLevelProductCollectionModel")]
    class SteamLevelProductCollectionModel: __il::Il2CppObject {
        fields {
            pub _levelIdToProductData: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::SteamLevelProductCollectionModel_LevelProductData>>>,
            pub _levelPackIdToProductData: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::SteamLevelProductCollectionModel_LevelPackProductData>>>,
            pub _levelPackRedirectionData: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::SteamLevelProductCollectionModel_LevelPackRedirectionData>>>,
            pub _maxPossibleInstalledDepots: i32,
        }
        types {
            #[cfg(feature = "SteamLevelProductCollectionModel+LevelDepotData")]
            pub LevelDepotData = crate::GlobalNamespace::SteamLevelProductCollectionModel_LevelDepotData;
            #[cfg(feature = "SteamLevelProductCollectionModel+LevelPackProductData")]
            pub LevelPackProductData = crate::GlobalNamespace::SteamLevelProductCollectionModel_LevelPackProductData;
            #[cfg(feature = "SteamLevelProductCollectionModel+LevelPackRedirectionData")]
            pub LevelPackRedirectionData = crate::GlobalNamespace::SteamLevelProductCollectionModel_LevelPackRedirectionData;
            #[cfg(feature = "SteamLevelProductCollectionModel+LevelProductData")]
            pub LevelProductData = crate::GlobalNamespace::SteamLevelProductCollectionModel_LevelProductData;
        }
        methods {
            inst fn GetLevelPackProductData(levelPackId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::SteamLevelProductCollectionModel_LevelPackProductData>;
            inst fn GetLevelPackRedirectionData(levelPackId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::SteamLevelProductCollectionModel_LevelPackRedirectionData>;
            inst fn GetLevelProductData(levelId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::SteamLevelProductCollectionModel_LevelProductData>;
            ctor fn New(levelProductsSOs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::SteamLevelProductPacksSO>>>);
            inst fn _ctor(levelProductsSOs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::SteamLevelProductPacksSO>>>) = ".ctor";
            inst fn get_levelProductDataCount() -> i32;
            inst fn get_levelProductsData() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::SteamLevelProductCollectionModel_LevelProductData>>>;
        }
    }
}
#[cfg(feature = "cordl_class_SteamLevelProductCollectionModel+LevelDepotData")]
cordl_type! {
    #[il2cpp("", "SteamLevelProductCollectionModel/LevelDepotData", feature = "SteamLevelProductCollectionModel+LevelDepotData")]
    class SteamLevelProductCollectionModel_LevelDepotData: __il::Il2CppObject {
        fields {
            pub checkDepots: bool,
            pub noEnvironmentKeywordsDepotId: u32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_SteamLevelProductCollectionModel+LevelPackProductData")]
cordl_type! {
    #[il2cpp("", "SteamLevelProductCollectionModel/LevelPackProductData", feature = "SteamLevelProductCollectionModel+LevelPackProductData")]
    class SteamLevelProductCollectionModel_LevelPackProductData: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::ILevelPackProductData_1<__il::Gc<crate::GlobalNamespace::SteamLevelProductCollectionModel_LevelProductData>>,
        }
        fields {
            pub _levelPackId: __il::Gc<__il::Il2CppString>,
            pub _bundleId: u32,
            pub _displayMode: crate::GlobalNamespace::ProductDisplayMode,
            pub _levelProductsData: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::SteamLevelProductCollectionModel_LevelProductData>>>,
        }
        methods {
            ctor fn New(levelPackId: __il::Gc<__il::Il2CppString>, bundleId: u32, levelProducts: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::SteamLevelProductCollectionModel_LevelProductData>>>);
            inst fn _ctor(levelPackId: __il::Gc<__il::Il2CppString>, bundleId: u32, levelProducts: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::SteamLevelProductCollectionModel_LevelProductData>>>) = ".ctor";
            inst fn get_bundleId() -> u32;
            inst fn get_displayMode() -> crate::GlobalNamespace::ProductDisplayMode;
            inst fn get_levelPackId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_levelProductsData() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::SteamLevelProductCollectionModel_LevelProductData>>>;
        }
    }
}
#[cfg(feature = "cordl_class_SteamLevelProductCollectionModel+LevelPackRedirectionData")]
cordl_type! {
    #[il2cpp("", "SteamLevelProductCollectionModel/LevelPackRedirectionData", feature = "SteamLevelProductCollectionModel+LevelPackRedirectionData")]
    class SteamLevelProductCollectionModel_LevelPackRedirectionData: __il::Il2CppObject {
        fields {
            pub _targetLevelPackId: __il::Gc<__il::Il2CppString>,
            pub _shouldOwnLevelPackId: __il::Gc<__il::Il2CppString>,
            pub _redirectedBundleId: u32,
            pub _validUntilDate: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_redirectedBundleId() -> u32;
            inst fn get_shouldOwnLevelPackId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_targetLevelPackId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_validUntilDate() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_SteamLevelProductCollectionModel+LevelProductData")]
cordl_type! {
    #[il2cpp("", "SteamLevelProductCollectionModel/LevelProductData", feature = "SteamLevelProductCollectionModel+LevelProductData")]
    class SteamLevelProductCollectionModel_LevelProductData: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::ILevelProductData,
        }
        fields {
            pub _levelId: __il::Gc<__il::Il2CppString>,
            pub _appId: u32,
            pub _levelDepotData: __il::Gc<crate::GlobalNamespace::SteamLevelProductCollectionModel_LevelDepotData>,
            pub _displayMode: crate::GlobalNamespace::ProductDisplayMode,
        }
        methods {
            ctor fn New(levelId: __il::Gc<__il::Il2CppString>, appId: u32);
            inst fn _ctor(levelId: __il::Gc<__il::Il2CppString>, appId: u32) = ".ctor";
            inst fn get_appId() -> u32;
            inst fn get_displayMode() -> crate::GlobalNamespace::ProductDisplayMode;
            inst fn get_levelDepotData() -> __il::Gc<crate::GlobalNamespace::SteamLevelProductCollectionModel_LevelDepotData>;
            inst fn get_levelId() -> __il::Gc<__il::Il2CppString>;
        }
    }
}

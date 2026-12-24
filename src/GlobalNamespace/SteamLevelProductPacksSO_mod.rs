use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SteamLevelProductPacksSO")]
cordl_type! {
    #[il2cpp("", "SteamLevelProductPacksSO", feature = "SteamLevelProductPacksSO")]
    class SteamLevelProductPacksSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        implements {
            crate::GlobalNamespace::ILevelPackProductDataContainer_2<__il::Gc<crate::GlobalNamespace::SteamLevelProductCollectionModel_LevelPackProductData>, __il::Gc<crate::GlobalNamespace::SteamLevelProductCollectionModel_LevelProductData>>,
        }
        fields {
            pub _levelPackProductData: __il::Gc<crate::GlobalNamespace::SteamLevelProductCollectionModel_LevelPackProductData>,
            pub _levelPackRedirectionData: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::SteamLevelProductCollectionModel_LevelPackRedirectionData>>>,
        }
        methods {
            inst fn ILevelPackProductDataContainer_SteamLevelProductCollectionModel_LevelPackProductData_SteamLevelProductCollectionModel_LevelProductData__SetLevelPackProductData(newLevelPackProductData: __il::Gc<crate::GlobalNamespace::SteamLevelProductCollectionModel_LevelPackProductData>) = "ILevelPackProductDataContainer<SteamLevelProductCollectionModel.LevelPackProductData,SteamLevelProductCollectionModel.LevelProductData>.SetLevelPackProductData";
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_levelPackProductData() -> __il::Gc<crate::GlobalNamespace::SteamLevelProductCollectionModel_LevelPackProductData>;
            inst fn get_levelPackRedirectionData() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::SteamLevelProductCollectionModel_LevelPackRedirectionData>>>;
        }
    }
}

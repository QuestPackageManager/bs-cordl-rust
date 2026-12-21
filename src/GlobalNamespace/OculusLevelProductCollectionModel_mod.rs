use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusLevelProductCollectionModel")]
cordl_type! {
    #[il2cpp("", "OculusLevelProductCollectionModel", feature = "OculusLevelProductCollectionModel")]
    class OculusLevelProductCollectionModel: __il::Il2CppObject {
        fields {
            pub _levelIdToProductData: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::OculusLevelProductCollectionModel_LevelProductData>>>,
            pub _levelPackIdToProductData: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::OculusLevelProductCollectionModel_LevelPackProductData>>>,
            pub _levelPackRedirectionData: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::OculusLevelProductCollectionModel_LevelPackRedirectionData>>>,
            pub _assetFileToSku: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>,
        }
        types {
            #[cfg(feature = "OculusLevelProductCollectionModel+AdditionalSkus")]
            pub AdditionalSkus = crate::GlobalNamespace::OculusLevelProductCollectionModel_AdditionalSkus;
            #[cfg(feature = "OculusLevelProductCollectionModel+LevelPackProductData")]
            pub LevelPackProductData = crate::GlobalNamespace::OculusLevelProductCollectionModel_LevelPackProductData;
            #[cfg(feature = "OculusLevelProductCollectionModel+LevelPackRedirectionData")]
            pub LevelPackRedirectionData = crate::GlobalNamespace::OculusLevelProductCollectionModel_LevelPackRedirectionData;
            #[cfg(feature = "OculusLevelProductCollectionModel+LevelProductData")]
            pub LevelProductData = crate::GlobalNamespace::OculusLevelProductCollectionModel_LevelProductData;
        }
        methods {
            inst fn GetLevelPackProductData(levelPackId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::OculusLevelProductCollectionModel_LevelPackProductData>;
            inst fn GetLevelPackRedirectionData(levelPackId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::OculusLevelProductCollectionModel_LevelPackRedirectionData>;
            inst fn GetLevelProductData(levelId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::OculusLevelProductCollectionModel_LevelProductData>;
            inst fn GetLevelSku(assetFile: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn InsertAdditionalSkuIfValid(levelId: __il::Gc<__il::Il2CppString>, additionalSku: __il::Gc<__il::Il2CppString>, additionalSkuType: crate::GlobalNamespace::BeatmapLevelDataVersion);
            ctor fn New(levelProductPacksSOs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::OculusLevelProductPacksSO>>>);
            inst fn _ctor(levelProductPacksSOs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::OculusLevelProductPacksSO>>>) = ".ctor";
            inst fn get_levelProductsData() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::OculusLevelProductCollectionModel_LevelProductData>>>;
        }
    }
}
#[cfg(feature = "cordl_class_OculusLevelProductCollectionModel+AdditionalSkus")]
cordl_type! {
    #[il2cpp("", "OculusLevelProductCollectionModel/AdditionalSkus", feature = "OculusLevelProductCollectionModel+AdditionalSkus")]
    class OculusLevelProductCollectionModel_AdditionalSkus: __il::Il2CppObject {
        fields {
            pub checkAdditionalSkus: bool,
            pub noEnvironmentKeywordsSku: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OculusLevelProductCollectionModel+LevelPackProductData")]
cordl_type! {
    #[il2cpp("", "OculusLevelProductCollectionModel/LevelPackProductData", feature = "OculusLevelProductCollectionModel+LevelPackProductData")]
    class OculusLevelProductCollectionModel_LevelPackProductData: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::ILevelPackProductData_1<__il::Gc<crate::GlobalNamespace::OculusLevelProductCollectionModel_LevelProductData>>,
        }
        fields {
            pub _levelPackId: __il::Gc<__il::Il2CppString>,
            pub _sku: __il::Gc<__il::Il2CppString>,
            pub _additionalSkus: __il::Gc<crate::GlobalNamespace::OculusLevelProductCollectionModel_AdditionalSkus>,
            pub _displayMode: crate::GlobalNamespace::ProductDisplayMode,
            pub _levelProductsData: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::OculusLevelProductCollectionModel_LevelProductData>>>,
        }
        methods {
            ctor fn New(levelPackId: __il::Gc<__il::Il2CppString>, sku: __il::Gc<__il::Il2CppString>, levelProductsData: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::OculusLevelProductCollectionModel_LevelProductData>>>);
            inst fn _ctor(levelPackId: __il::Gc<__il::Il2CppString>, sku: __il::Gc<__il::Il2CppString>, levelProductsData: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::OculusLevelProductCollectionModel_LevelProductData>>>) = ".ctor";
            inst fn get_additionalSkus() -> __il::Gc<crate::GlobalNamespace::OculusLevelProductCollectionModel_AdditionalSkus>;
            inst fn get_displayMode() -> crate::GlobalNamespace::ProductDisplayMode;
            inst fn get_levelPackId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_levelProductsData() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::OculusLevelProductCollectionModel_LevelProductData>>>;
            inst fn get_sku() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_OculusLevelProductCollectionModel+LevelPackRedirectionData")]
cordl_type! {
    #[il2cpp("", "OculusLevelProductCollectionModel/LevelPackRedirectionData", feature = "OculusLevelProductCollectionModel+LevelPackRedirectionData")]
    class OculusLevelProductCollectionModel_LevelPackRedirectionData: __il::Il2CppObject {
        fields {
            pub _targetLevelPackId: __il::Gc<__il::Il2CppString>,
            pub _shouldOwnLevelPackId: __il::Gc<__il::Il2CppString>,
            pub _redirectedSku: __il::Gc<__il::Il2CppString>,
            pub _validUntilDate: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_redirectedSku() -> __il::Gc<__il::Il2CppString>;
            inst fn get_shouldOwnLevelPackId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_targetLevelPackId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_validUntilDate() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_OculusLevelProductCollectionModel+LevelProductData")]
cordl_type! {
    #[il2cpp("", "OculusLevelProductCollectionModel/LevelProductData", feature = "OculusLevelProductCollectionModel+LevelProductData")]
    class OculusLevelProductCollectionModel_LevelProductData: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::ILevelProductData,
        }
        fields {
            pub _levelId: __il::Gc<__il::Il2CppString>,
            pub _sku: __il::Gc<__il::Il2CppString>,
            pub _additionalSkus: __il::Gc<crate::GlobalNamespace::OculusLevelProductCollectionModel_AdditionalSkus>,
            pub _displayMode: crate::GlobalNamespace::ProductDisplayMode,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_additionalSkus() -> __il::Gc<crate::GlobalNamespace::OculusLevelProductCollectionModel_AdditionalSkus>;
            inst fn get_displayMode() -> crate::GlobalNamespace::ProductDisplayMode;
            inst fn get_levelId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_sku() -> __il::Gc<__il::Il2CppString>;
        }
    }
}

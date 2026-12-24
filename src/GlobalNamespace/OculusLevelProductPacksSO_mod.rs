use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusLevelProductPacksSO")]
cordl_type! {
    #[il2cpp("", "OculusLevelProductPacksSO", feature = "OculusLevelProductPacksSO")]
    class OculusLevelProductPacksSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        implements {
            crate::GlobalNamespace::ILevelPackProductDataContainer_2<__il::Gc<crate::GlobalNamespace::OculusLevelProductCollectionModel_LevelPackProductData>, __il::Gc<crate::GlobalNamespace::OculusLevelProductCollectionModel_LevelProductData>>,
        }
        fields {
            pub _levelPackProductData: __il::Gc<crate::GlobalNamespace::OculusLevelProductCollectionModel_LevelPackProductData>,
            pub _levelPackRedirectionData: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::OculusLevelProductCollectionModel_LevelPackRedirectionData>>>,
        }
        methods {
            inst fn ILevelPackProductDataContainer_OculusLevelProductCollectionModel_LevelPackProductData_OculusLevelProductCollectionModel_LevelProductData__SetLevelPackProductData(newLevelPackProductData: __il::Gc<crate::GlobalNamespace::OculusLevelProductCollectionModel_LevelPackProductData>) = "ILevelPackProductDataContainer<OculusLevelProductCollectionModel.LevelPackProductData,OculusLevelProductCollectionModel.LevelProductData>.SetLevelPackProductData";
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_levelPackProductData() -> __il::Gc<crate::GlobalNamespace::OculusLevelProductCollectionModel_LevelPackProductData>;
            inst fn get_levelPackRedirectionData() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::OculusLevelProductCollectionModel_LevelPackRedirectionData>>>;
        }
    }
}

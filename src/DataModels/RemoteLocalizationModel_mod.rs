use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DataModels+RemoteLocalizationModel")]
cordl_type! {
    #[il2cpp("DataModels", "RemoteLocalizationModel", feature = "DataModels+RemoteLocalizationModel")]
    class RemoteLocalizationModel: __il::Il2CppObject {
        implements {
            crate::Zenject::IInitializable,
        }
        fields {
            pub _localizationModel: __il::Gc<crate::BGLib::Polyglot::LocalizationModel>,
            pub _metaRemoteAssetsManager: __il::Gc<crate::BGLib::MetaRemoteAssets::MetaRemoteAssetsManager>,
            pub _loadingTask: __il::Gc<crate::System::Threading::Tasks::Task>,
        }
        methods {
            inst fn HandleDidCatalogLoadOrUpdate();
            inst fn Initialize();
            inst fn LoadAdditionalLocalizationAsync(prevLoadingTask: __il::Gc<crate::System::Threading::Tasks::Task>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New(localizationModel: __il::Gc<crate::BGLib::Polyglot::LocalizationModel>, metaRemoteAssetsManager: __il::Gc<crate::BGLib::MetaRemoteAssets::MetaRemoteAssetsManager>);
            inst fn _ctor(localizationModel: __il::Gc<crate::BGLib::Polyglot::LocalizationModel>, metaRemoteAssetsManager: __il::Gc<crate::BGLib::MetaRemoteAssets::MetaRemoteAssetsManager>) = ".ctor";
        }
    }
}

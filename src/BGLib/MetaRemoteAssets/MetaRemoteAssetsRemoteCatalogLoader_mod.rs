use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+MetaRemoteAssets+MetaRemoteAssetsRemoteCatalogLoader")]
cordl_type! {
    #[il2cpp("BGLib.MetaRemoteAssets", "MetaRemoteAssetsRemoteCatalogLoader", feature = "BGLib+MetaRemoteAssets+MetaRemoteAssetsRemoteCatalogLoader")]
    class MetaRemoteAssetsRemoteCatalogLoader: __il::Il2CppObject {
        implements {
            crate::BGLib::MetaRemoteAssets::IRemoteCatalogLoader,
        }
        methods {
            inst fn LoadRemoteCatalogAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}

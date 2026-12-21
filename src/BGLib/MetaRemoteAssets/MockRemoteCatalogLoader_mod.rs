use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+MetaRemoteAssets+MockRemoteCatalogLoader")]
cordl_type! {
    #[il2cpp("BGLib.MetaRemoteAssets", "MockRemoteCatalogLoader", feature = "BGLib+MetaRemoteAssets+MockRemoteCatalogLoader")]
    class MockRemoteCatalogLoader: __il::Il2CppObject {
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

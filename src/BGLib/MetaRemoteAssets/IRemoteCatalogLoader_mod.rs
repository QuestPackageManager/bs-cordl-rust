use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+MetaRemoteAssets+IRemoteCatalogLoader")]
cordl_type! {
    #[il2cpp("BGLib.MetaRemoteAssets", "IRemoteCatalogLoader", feature = "BGLib+MetaRemoteAssets+IRemoteCatalogLoader")]
    interface IRemoteCatalogLoader, contract = IRemoteCatalogLoader_Methods {
        methods {
            virtual(0) fn LoadRemoteCatalogAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+ResourceProviders+DownloadOnlyLocation"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceProviders", "DownloadOnlyLocation", feature = "UnityEngine+ResourceManagement+ResourceProviders+DownloadOnlyLocation")]
    class DownloadOnlyLocation: crate::UnityEngine::ResourceManagement::ResourceLocations::LocationWrapper {
        methods {
            ctor fn New(location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>);
            inst fn _ctor(location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>) = ".ctor";
        }
    }
}

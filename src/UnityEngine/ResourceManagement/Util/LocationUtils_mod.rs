use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+Util+LocationUtils")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "LocationUtils", feature = "UnityEngine+ResourceManagement+Util+LocationUtils")]
    class LocationUtils: __il::Il2CppObject {
        methods {
            static fn DependenciesEqual(deps1: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>, deps2: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>) -> bool;
            static fn LocationEquals(loc1: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, loc2: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>) -> bool;
        }
    }
}

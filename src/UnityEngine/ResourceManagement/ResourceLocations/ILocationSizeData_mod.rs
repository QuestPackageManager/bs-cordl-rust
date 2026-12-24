use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+ResourceLocations+ILocationSizeData")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceLocations", "ILocationSizeData", feature = "UnityEngine+ResourceManagement+ResourceLocations+ILocationSizeData")]
    interface ILocationSizeData, contract = ILocationSizeData_Methods {
        methods {
            virtual(0) fn ComputeSize(location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, resourceManager: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>) -> i64;
        }
    }
}

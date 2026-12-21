use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+ResourceLocations+ResourceLocationComparer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceLocations", "ResourceLocationComparer", feature = "UnityEngine+ResourceManagement+ResourceLocations+ResourceLocationComparer")]
    class ResourceLocationComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEqualityComparer_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>,
        }
        methods {
            inst fn Equals(x: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, y: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>) -> bool;
            inst fn GetHashCode(obj: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}

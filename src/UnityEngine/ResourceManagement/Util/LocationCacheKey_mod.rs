use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+Util+LocationCacheKey")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "LocationCacheKey", feature = "UnityEngine+ResourceManagement+Util+LocationCacheKey")]
    class LocationCacheKey: __il::Il2CppObject {
        implements {
            crate::System::IEquatable_1<__il::Gc<crate::UnityEngine::ResourceManagement::Util::IOperationCacheKey>>,
            crate::UnityEngine::ResourceManagement::Util::IOperationCacheKey,
        }
        fields {
            pub m_Location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>,
            pub m_DesiredType: __il::Gc<crate::System::Type>,
        }
        methods {
            inst fn Equals_IOperationCacheKey1(other: __il::Gc<crate::UnityEngine::ResourceManagement::Util::IOperationCacheKey>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_LocationCacheKey2(other: __il::Gc<crate::UnityEngine::ResourceManagement::Util::LocationCacheKey>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, desiredType: __il::Gc<crate::System::Type>);
            inst fn _ctor(location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, desiredType: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}

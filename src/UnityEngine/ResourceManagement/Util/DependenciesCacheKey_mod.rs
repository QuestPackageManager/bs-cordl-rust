use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+Util+DependenciesCacheKey")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "DependenciesCacheKey", feature = "UnityEngine+ResourceManagement+Util+DependenciesCacheKey")]
    class DependenciesCacheKey: __il::Il2CppObject {
        implements {
            crate::System::IEquatable_1<__il::Gc<crate::UnityEngine::ResourceManagement::Util::IOperationCacheKey>>,
            crate::UnityEngine::ResourceManagement::Util::IOperationCacheKey,
        }
        fields {
            pub m_Dependencies: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>,
            pub m_DependenciesHash: i32,
        }
        methods {
            inst fn Equals_DependenciesCacheKey2(other: __il::Gc<crate::UnityEngine::ResourceManagement::Util::DependenciesCacheKey>) -> bool = "Equals";
            inst fn Equals_IOperationCacheKey1(other: __il::Gc<crate::UnityEngine::ResourceManagement::Util::IOperationCacheKey>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(dependencies: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>, dependenciesHash: i32);
            inst fn _ctor(dependencies: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>, dependenciesHash: i32) = ".ctor";
        }
    }
}

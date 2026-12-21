use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+Util+LRUCacheAllocationStrategy")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "LRUCacheAllocationStrategy", feature = "UnityEngine+ResourceManagement+Util+LRUCacheAllocationStrategy")]
    class LRUCacheAllocationStrategy: __il::Il2CppObject {
        implements {
            crate::UnityEngine::ResourceManagement::Util::IAllocationStrategy,
        }
        fields {
            pub m_poolMaxSize: i32,
            pub m_poolInitialCapacity: i32,
            pub m_poolCacheMaxSize: i32,
            pub m_poolCache: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>>>,
            pub m_cache: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>>>,
        }
        methods {
            inst fn GetPool() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>;
            ctor fn New(poolMaxSize: i32, poolCapacity: i32, poolCacheMaxSize: i32, initialPoolCacheCapacity: i32);
            inst fn Release(typeHash: i32, obj: __il::Gc<__il::Il2CppObject>);
            inst fn ReleasePool(pool: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>);
            inst fn _New(_cordl_type: __il::Gc<crate::System::Type>, typeHash: i32) -> __il::Gc<__il::Il2CppObject> = "New";
            inst fn _ctor(poolMaxSize: i32, poolCapacity: i32, poolCacheMaxSize: i32, initialPoolCacheCapacity: i32) = ".ctor";
        }
    }
}

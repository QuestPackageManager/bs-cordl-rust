use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+PoolableStaticMemoryPool_1")]
cordl_type! {
    #[il2cpp("Zenject", "PoolableStaticMemoryPool`1", feature = "Zenject+PoolableStaticMemoryPool_1")]
    class PoolableStaticMemoryPool_1<TValue>: crate::Zenject::StaticMemoryPool_1<TValue> {
        methods {
            ctor fn New();
            static fn OnDespawned(value: TValue);
            static fn OnSpawned(value: TValue);
            inst fn _ctor() = ".ctor";
        }
    }
}

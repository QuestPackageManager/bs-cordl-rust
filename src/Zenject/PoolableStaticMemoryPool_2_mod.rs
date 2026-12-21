use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+PoolableStaticMemoryPool_2")]
cordl_type! {
    #[il2cpp("Zenject", "PoolableStaticMemoryPool`2", feature = "Zenject+PoolableStaticMemoryPool_2")]
    class PoolableStaticMemoryPool_2<TParam1, TValue>: crate::Zenject::StaticMemoryPool_2<TParam1, TValue> {
        methods {
            ctor fn New();
            static fn OnDespawned(value: TValue);
            static fn OnSpawned(p1: TParam1, value: TValue);
            inst fn _ctor() = ".ctor";
        }
    }
}

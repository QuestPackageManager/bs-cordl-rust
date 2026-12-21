use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+PoolableStaticMemoryPool_3")]
cordl_type! {
    #[il2cpp("Zenject", "PoolableStaticMemoryPool`3", feature = "Zenject+PoolableStaticMemoryPool_3")]
    class PoolableStaticMemoryPool_3<TParam1, TParam2, TValue>: crate::Zenject::StaticMemoryPool_3<TParam1, TParam2, TValue> {
        methods {
            ctor fn New();
            static fn OnDespawned(value: TValue);
            static fn OnSpawned(p1: TParam1, p2: TParam2, value: TValue);
            inst fn _ctor() = ".ctor";
        }
    }
}

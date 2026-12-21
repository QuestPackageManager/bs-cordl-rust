use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+PoolableStaticMemoryPool_4")]
cordl_type! {
    #[il2cpp("Zenject", "PoolableStaticMemoryPool`4", feature = "Zenject+PoolableStaticMemoryPool_4")]
    class PoolableStaticMemoryPool_4<TParam1, TParam2, TParam3, TValue>: crate::Zenject::StaticMemoryPool_4<TParam1, TParam2, TParam3, TValue> {
        methods {
            ctor fn New();
            static fn OnDespawned(value: TValue);
            static fn OnSpawned(p1: TParam1, p2: TParam2, p3: TParam3, value: TValue);
            inst fn _ctor() = ".ctor";
        }
    }
}

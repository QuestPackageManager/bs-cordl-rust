use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+PoolableStaticMemoryPool_5")]
cordl_type! {
    #[il2cpp("Zenject", "PoolableStaticMemoryPool`5", feature = "Zenject+PoolableStaticMemoryPool_5")]
    class PoolableStaticMemoryPool_5<TParam1, TParam2, TParam3, TParam4, TValue>: crate::Zenject::StaticMemoryPool_5<TParam1, TParam2, TParam3, TParam4, TValue> {
        methods {
            ctor fn New();
            static fn OnDespawned(value: TValue);
            static fn OnSpawned(p1: TParam1, p2: TParam2, p3: TParam3, p4: TParam4, value: TValue);
            inst fn _ctor() = ".ctor";
        }
    }
}

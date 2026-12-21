use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+PoolableStaticMemoryPool_6")]
cordl_type! {
    #[il2cpp("Zenject", "PoolableStaticMemoryPool`6", feature = "Zenject+PoolableStaticMemoryPool_6")]
    class PoolableStaticMemoryPool_6<TParam1, TParam2, TParam3, TParam4, TParam5, TValue>: crate::Zenject::StaticMemoryPool_6<TParam1, TParam2, TParam3, TParam4, TParam5, TValue> {
        methods {
            ctor fn New();
            static fn OnDespawned(value: TValue);
            static fn OnSpawned(p1: TParam1, p2: TParam2, p3: TParam3, p4: TParam4, p5: TParam5, value: TValue);
            inst fn _ctor() = ".ctor";
        }
    }
}

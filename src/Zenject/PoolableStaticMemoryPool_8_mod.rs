use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+PoolableStaticMemoryPool_8")]
cordl_type! {
    #[il2cpp("Zenject", "PoolableStaticMemoryPool`8", feature = "Zenject+PoolableStaticMemoryPool_8")]
    class PoolableStaticMemoryPool_8<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TParam7, TValue>: crate::Zenject::StaticMemoryPool_8<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TParam7, TValue> {
        methods {
            ctor fn New();
            static fn OnDespawned(value: TValue);
            static fn OnSpawned(p1: TParam1, p2: TParam2, p3: TParam3, p4: TParam4, p5: TParam5, p6: TParam6, p7: TParam7, value: TValue);
            inst fn _ctor() = ".ctor";
        }
    }
}

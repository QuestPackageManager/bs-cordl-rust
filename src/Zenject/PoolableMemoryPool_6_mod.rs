use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+PoolableMemoryPool_6")]
cordl_type! {
    #[il2cpp("Zenject", "PoolableMemoryPool`6", feature = "Zenject+PoolableMemoryPool_6")]
    class PoolableMemoryPool_6<TParam1, TParam2, TParam3, TParam4, TParam5, TValue>: crate::Zenject::MemoryPool_6<TParam1, TParam2, TParam3, TParam4, TParam5, TValue> {
        methods {
            ctor fn New();
            virtual(16) fn OnDespawned(item: TValue);
            virtual(23) fn Reinitialize(p1: TParam1, p2: TParam2, p3: TParam3, p4: TParam4, p5: TParam5, item: TValue);
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}

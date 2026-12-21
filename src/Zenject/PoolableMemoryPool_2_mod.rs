use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+PoolableMemoryPool_2")]
cordl_type! {
    #[il2cpp("Zenject", "PoolableMemoryPool`2", feature = "Zenject+PoolableMemoryPool_2")]
    class PoolableMemoryPool_2<TParam1, TValue>: crate::Zenject::MemoryPool_2<TParam1, TValue> {
        methods {
            ctor fn New();
            virtual(16) fn OnDespawned(item: TValue);
            virtual(23) fn Reinitialize(p1: TParam1, item: TValue);
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}

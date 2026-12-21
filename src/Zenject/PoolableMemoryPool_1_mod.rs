use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+PoolableMemoryPool_1")]
cordl_type! {
    #[il2cpp("Zenject", "PoolableMemoryPool`1", feature = "Zenject+PoolableMemoryPool_1")]
    class PoolableMemoryPool_1<TValue>: crate::Zenject::MemoryPool_1<TValue> {
        methods {
            ctor fn New();
            virtual(16) fn OnDespawned(item: TValue);
            virtual(23) fn Reinitialize(item: TValue);
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}

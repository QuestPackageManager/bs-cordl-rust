use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+MemoryPool_1")]
cordl_type! {
    #[il2cpp("Zenject", "MemoryPool`1", feature = "Zenject+MemoryPool_1")]
    class MemoryPool_1<TValue>: crate::Zenject::MemoryPoolBase_1<TValue> {
        implements {
            crate::Zenject::IDespawnableMemoryPool_1<TValue>,
            crate::Zenject::IFactory,
            crate::Zenject::IFactory_1<TValue>,
            crate::Zenject::IMemoryPool,
            crate::Zenject::IMemoryPool_1<TValue>,
        }
        methods {
            ctor fn New();
            virtual(23) fn Reinitialize(item: TValue);
            inst fn Spawn() -> TValue;
            inst fn Zenject_IFactory_TValue__Create() -> TValue = "Zenject.IFactory<TValue>.Create";
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}

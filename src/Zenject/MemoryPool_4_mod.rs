use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+MemoryPool_4")]
cordl_type! {
    #[il2cpp("Zenject", "MemoryPool`4", feature = "Zenject+MemoryPool_4")]
    class MemoryPool_4<TParam1, TParam2, TParam3, TValue>: crate::Zenject::MemoryPoolBase_1<TValue> {
        implements {
            crate::Zenject::IDespawnableMemoryPool_1<TValue>,
            crate::Zenject::IFactory,
            crate::Zenject::IFactory_4<TParam1, TParam2, TParam3, TValue>,
            crate::Zenject::IMemoryPool,
            crate::Zenject::IMemoryPool_4<TParam1, TParam2, TParam3, TValue>,
        }
        methods {
            ctor fn New();
            virtual(23) fn Reinitialize(p1: TParam1, p2: TParam2, p3: TParam3, item: TValue);
            inst fn Spawn(param1: TParam1, param2: TParam2, param3: TParam3) -> TValue;
            inst fn Zenject_IFactory_TParam1_TParam2_TParam3_TValue__Create(p1: TParam1, p2: TParam2, p3: TParam3) -> TValue = "Zenject.IFactory<TParam1,TParam2,TParam3,TValue>.Create";
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}

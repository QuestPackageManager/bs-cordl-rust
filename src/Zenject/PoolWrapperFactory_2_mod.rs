use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+PoolWrapperFactory_2")]
cordl_type! {
    #[il2cpp("Zenject", "PoolWrapperFactory`2", feature = "Zenject+PoolWrapperFactory_2")]
    class PoolWrapperFactory_2<TParam1, TValue>: __il::Il2CppObject {
        implements {
            crate::Zenject::IFactory,
            crate::Zenject::IFactory_2<TParam1, TValue>,
        }
        fields {
            pub _pool: __il::Gc<crate::Zenject::IMemoryPool_2<TParam1, TValue>>,
        }
        methods {
            inst fn Create(arg: TParam1) -> TValue;
            ctor fn New(pool: __il::Gc<crate::Zenject::IMemoryPool_2<TParam1, TValue>>);
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor(pool: __il::Gc<crate::Zenject::IMemoryPool_2<TParam1, TValue>>) = ".ctor";
        }
    }
}

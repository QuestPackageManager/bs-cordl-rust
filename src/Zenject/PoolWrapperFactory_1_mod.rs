use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+PoolWrapperFactory_1")]
cordl_type! {
    #[il2cpp("Zenject", "PoolWrapperFactory`1", feature = "Zenject+PoolWrapperFactory_1")]
    class PoolWrapperFactory_1<T>: __il::Il2CppObject {
        implements {
            crate::Zenject::IFactory,
            crate::Zenject::IFactory_1<T>,
        }
        fields {
            pub _pool: __il::Gc<crate::Zenject::IMemoryPool_1<T>>,
        }
        methods {
            inst fn Create() -> T;
            ctor fn New(pool: __il::Gc<crate::Zenject::IMemoryPool_1<T>>);
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor(pool: __il::Gc<crate::Zenject::IMemoryPool_1<T>>) = ".ctor";
        }
    }
}

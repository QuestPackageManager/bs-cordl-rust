use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+FactoryProviderWrapper_1")]
cordl_type! {
    #[il2cpp("Zenject", "FactoryProviderWrapper`1", feature = "Zenject+FactoryProviderWrapper_1")]
    class FactoryProviderWrapper_1<TContract>: __il::Il2CppObject {
        implements {
            crate::Zenject::IFactory,
            crate::Zenject::IFactory_1<TContract>,
        }
        fields {
            pub _provider: __il::Gc<crate::Zenject::IProvider>,
            pub _injectContext: __il::Gc<crate::Zenject::InjectContext>,
        }
        methods {
            inst fn Create() -> TContract;
            ctor fn New(provider: __il::Gc<crate::Zenject::IProvider>, injectContext: __il::Gc<crate::Zenject::InjectContext>);
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor(provider: __il::Gc<crate::Zenject::IProvider>, injectContext: __il::Gc<crate::Zenject::InjectContext>) = ".ctor";
        }
    }
}

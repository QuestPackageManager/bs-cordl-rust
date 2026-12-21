use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+Internal+DecoratorProvider_1")]
cordl_type! {
    #[il2cpp("Zenject.Internal", "DecoratorProvider`1", feature = "Zenject+Internal+DecoratorProvider_1")]
    class DecoratorProvider_1<TContract>: __il::Il2CppObject {
        implements {
            crate::Zenject::Internal::IDecoratorProvider,
        }
        fields {
            pub _cachedInstances: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::Zenject::IProvider>, __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>>>,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _factoryBindIds: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::Guid>>,
            pub _decoratorFactories: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::IFactory_2<TContract, TContract>>>>,
        }
        methods {
            inst fn AddFactoryId(factoryBindId: crate::System::Guid);
            inst fn DecorateInstance(instance: __il::Gc<__il::Il2CppObject>, context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetAllInstances(provider: __il::Gc<crate::Zenject::IProvider>, context: __il::Gc<crate::Zenject::InjectContext>, buffer: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>);
            inst fn LazyInitializeDecoratorFactories();
            ctor fn New(container: __il::Gc<crate::Zenject::DiContainer>);
            inst fn WrapProviderInstances(provider: __il::Gc<crate::Zenject::IProvider>, context: __il::Gc<crate::Zenject::InjectContext>, buffer: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>);
            inst fn _ctor(container: __il::Gc<crate::Zenject::DiContainer>) = ".ctor";
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+PrefabResourceBindingFinalizer")]
cordl_type! {
    #[il2cpp("Zenject", "PrefabResourceBindingFinalizer", feature = "Zenject+PrefabResourceBindingFinalizer")]
    class PrefabResourceBindingFinalizer: crate::Zenject::ProviderBindingFinalizer {
        fields {
            pub _gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>,
            pub _resourcePath: __il::Gc<__il::Il2CppString>,
            pub _providerFactory: __il::Gc<crate::System::Func_3<__il::Gc<crate::System::Type>, __il::Gc<crate::Zenject::IPrefabInstantiator>, __il::Gc<crate::Zenject::IProvider>>>,
        }
        methods {
            inst fn FinalizeBindingConcrete(container: __il::Gc<crate::Zenject::DiContainer>, concreteTypes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Type>>>);
            inst fn FinalizeBindingSelf(container: __il::Gc<crate::Zenject::DiContainer>);
            ctor fn New(bindInfo: __il::Gc<crate::Zenject::BindInfo>, gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>, resourcePath: __il::Gc<__il::Il2CppString>, providerFactory: __il::Gc<crate::System::Func_3<__il::Gc<crate::System::Type>, __il::Gc<crate::Zenject::IPrefabInstantiator>, __il::Gc<crate::Zenject::IProvider>>>);
            virtual(6) fn OnFinalizeBinding(container: __il::Gc<crate::Zenject::DiContainer>);
            inst fn _ctor(bindInfo: __il::Gc<crate::Zenject::BindInfo>, gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>, resourcePath: __il::Gc<__il::Il2CppString>, providerFactory: __il::Gc<crate::System::Func_3<__il::Gc<crate::System::Type>, __il::Gc<crate::Zenject::IPrefabInstantiator>, __il::Gc<crate::Zenject::IProvider>>>) = ".ctor";
        }
    }
}

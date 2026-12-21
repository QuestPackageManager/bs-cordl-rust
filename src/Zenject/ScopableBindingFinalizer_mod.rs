use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ScopableBindingFinalizer")]
cordl_type! {
    #[il2cpp("Zenject", "ScopableBindingFinalizer", feature = "Zenject+ScopableBindingFinalizer")]
    class ScopableBindingFinalizer: crate::Zenject::ProviderBindingFinalizer {
        fields {
            pub _providerFactory: __il::Gc<crate::System::Func_3<__il::Gc<crate::Zenject::DiContainer>, __il::Gc<crate::System::Type>, __il::Gc<crate::Zenject::IProvider>>>,
        }
        methods {
            inst fn FinalizeBindingConcrete(container: __il::Gc<crate::Zenject::DiContainer>, concreteTypes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Type>>>);
            inst fn FinalizeBindingSelf(container: __il::Gc<crate::Zenject::DiContainer>);
            ctor fn New(bindInfo: __il::Gc<crate::Zenject::BindInfo>, providerFactory: __il::Gc<crate::System::Func_3<__il::Gc<crate::Zenject::DiContainer>, __il::Gc<crate::System::Type>, __il::Gc<crate::Zenject::IProvider>>>);
            virtual(6) fn OnFinalizeBinding(container: __il::Gc<crate::Zenject::DiContainer>);
            inst fn _ctor(bindInfo: __il::Gc<crate::Zenject::BindInfo>, providerFactory: __il::Gc<crate::System::Func_3<__il::Gc<crate::Zenject::DiContainer>, __il::Gc<crate::System::Type>, __il::Gc<crate::Zenject::IProvider>>>) = ".ctor";
        }
    }
}

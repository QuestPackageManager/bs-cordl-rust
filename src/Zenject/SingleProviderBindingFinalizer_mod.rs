use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SingleProviderBindingFinalizer")]
cordl_type! {
    #[il2cpp("Zenject", "SingleProviderBindingFinalizer", feature = "Zenject+SingleProviderBindingFinalizer")]
    class SingleProviderBindingFinalizer: crate::Zenject::ProviderBindingFinalizer {
        fields {
            pub _providerFactory: __il::Gc<crate::System::Func_3<__il::Gc<crate::Zenject::DiContainer>, __il::Gc<crate::System::Type>, __il::Gc<crate::Zenject::IProvider>>>,
        }
        methods {
            ctor fn New(bindInfo: __il::Gc<crate::Zenject::BindInfo>, providerFactory: __il::Gc<crate::System::Func_3<__il::Gc<crate::Zenject::DiContainer>, __il::Gc<crate::System::Type>, __il::Gc<crate::Zenject::IProvider>>>);
            virtual(6) fn OnFinalizeBinding(container: __il::Gc<crate::Zenject::DiContainer>);
            inst fn _ctor(bindInfo: __il::Gc<crate::Zenject::BindInfo>, providerFactory: __il::Gc<crate::System::Func_3<__il::Gc<crate::Zenject::DiContainer>, __il::Gc<crate::System::Type>, __il::Gc<crate::Zenject::IProvider>>>) = ".ctor";
        }
    }
}

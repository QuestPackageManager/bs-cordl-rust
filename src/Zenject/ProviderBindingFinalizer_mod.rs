use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ProviderBindingFinalizer")]
cordl_type! {
    #[il2cpp("Zenject", "ProviderBindingFinalizer", feature = "Zenject+ProviderBindingFinalizer")]
    class ProviderBindingFinalizer: __il::Il2CppObject, contract = ProviderBindingFinalizer_Methods {
        implements {
            crate::Zenject::IBindingFinalizer,
        }
        fields {
            pub _skipDisposableForIfNotBound: bool,
            pub _BindInfo_k__BackingField: __il::Gc<crate::Zenject::BindInfo>,
        }
        methods {
            inst fn FinalizeBinding(container: __il::Gc<crate::Zenject::DiContainer>);
            inst fn GetScope() -> crate::Zenject::ScopeTypes;
            ctor fn New(bindInfo: __il::Gc<crate::Zenject::BindInfo>);
            abstract(6) fn OnFinalizeBinding(container: __il::Gc<crate::Zenject::DiContainer>);
            inst fn RegisterProviderForAllContracts(container: __il::Gc<crate::Zenject::DiContainer>, provider: __il::Gc<crate::Zenject::IProvider>);
            inst fn RegisterProviderPerContract(container: __il::Gc<crate::Zenject::DiContainer>, providerFunc: __il::Gc<crate::System::Func_3<__il::Gc<crate::Zenject::DiContainer>, __il::Gc<crate::System::Type>, __il::Gc<crate::Zenject::IProvider>>>);
            inst fn RegisterProvider_IProvider0<TContract>(container: __il::Gc<crate::Zenject::DiContainer>, provider: __il::Gc<crate::Zenject::IProvider>) = "RegisterProvider";
            inst fn RegisterProvider_Type_IProvider1(container: __il::Gc<crate::Zenject::DiContainer>, contractType: __il::Gc<crate::System::Type>, provider: __il::Gc<crate::Zenject::IProvider>) = "RegisterProvider";
            inst fn RegisterProvidersForAllContractsPerConcreteType(container: __il::Gc<crate::Zenject::DiContainer>, concreteTypes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Type>>>, providerFunc: __il::Gc<crate::System::Func_3<__il::Gc<crate::Zenject::DiContainer>, __il::Gc<crate::System::Type>, __il::Gc<crate::Zenject::IProvider>>>);
            inst fn RegisterProvidersPerContractAndConcreteType(container: __il::Gc<crate::Zenject::DiContainer>, concreteTypes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Type>>>, providerFunc: __il::Gc<crate::System::Func_3<__il::Gc<crate::System::Type>, __il::Gc<crate::System::Type>, __il::Gc<crate::Zenject::IProvider>>>);
            inst fn ShouldSkipDisposableForIfNotBound(container: __il::Gc<crate::Zenject::DiContainer>) -> bool;
            inst fn ValidateBindTypes(concreteType: __il::Gc<crate::System::Type>, contractType: __il::Gc<crate::System::Type>) -> bool;
            inst fn _ctor(bindInfo: __il::Gc<crate::Zenject::BindInfo>) = ".ctor";
            inst fn get_BindInfo() -> __il::Gc<crate::Zenject::BindInfo>;
            inst fn get_BindingInheritanceMethod() -> crate::Zenject::BindingInheritanceMethods;
            inst fn set_BindInfo(value: __il::Gc<crate::Zenject::BindInfo>);
        }
    }
}

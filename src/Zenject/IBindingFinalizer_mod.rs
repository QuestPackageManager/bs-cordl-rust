use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IBindingFinalizer")]
cordl_type! {
    #[il2cpp("Zenject", "IBindingFinalizer", feature = "Zenject+IBindingFinalizer")]
    interface IBindingFinalizer, contract = IBindingFinalizer_Methods {
        methods {
            virtual(1) fn FinalizeBinding(container: __il::Gc<crate::Zenject::DiContainer>);
            virtual(0) fn get_BindingInheritanceMethod() -> crate::Zenject::BindingInheritanceMethods;
        }
    }
}

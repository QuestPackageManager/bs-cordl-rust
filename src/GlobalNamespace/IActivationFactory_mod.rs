use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IActivationFactory")]
cordl_type! {
    #[il2cpp("", "IActivationFactory", feature = "IActivationFactory")]
    interface IActivationFactory, contract = IActivationFactory_Methods {
        methods {
            virtual(0) fn ActivateInstance() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}

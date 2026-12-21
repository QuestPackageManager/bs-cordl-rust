use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+NullBindingFinalizer")]
cordl_type! {
    #[il2cpp("Zenject", "NullBindingFinalizer", feature = "Zenject+NullBindingFinalizer")]
    class NullBindingFinalizer: __il::Il2CppObject {
        implements {
            crate::Zenject::IBindingFinalizer,
        }
        methods {
            inst fn FinalizeBinding(container: __il::Gc<crate::Zenject::DiContainer>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_BindingInheritanceMethod() -> crate::Zenject::BindingInheritanceMethods;
        }
    }
}

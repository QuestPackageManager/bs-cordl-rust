use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+BindStatement")]
cordl_type! {
    #[il2cpp("Zenject", "BindStatement", feature = "Zenject+BindStatement")]
    class BindStatement: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _disposables: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::IDisposable>>>,
            pub _bindingFinalizer: __il::Gc<crate::Zenject::IBindingFinalizer>,
        }
        methods {
            inst fn AddDisposable(disposable: __il::Gc<crate::System::IDisposable>);
            inst fn AssertHasFinalizer();
            inst fn Dispose();
            inst fn FinalizeBinding(container: __il::Gc<crate::Zenject::DiContainer>);
            ctor fn New();
            inst fn Reset();
            inst fn SetFinalizer(bindingFinalizer: __il::Gc<crate::Zenject::IBindingFinalizer>);
            inst fn SpawnBindInfo() -> __il::Gc<crate::Zenject::BindInfo>;
            inst fn _ctor() = ".ctor";
            inst fn get_BindingInheritanceMethod() -> crate::Zenject::BindingInheritanceMethods;
            inst fn get_HasFinalizer() -> bool;
        }
    }
}

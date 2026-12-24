use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+Internal+IDecoratorProvider")]
cordl_type! {
    #[il2cpp("Zenject.Internal", "IDecoratorProvider", feature = "Zenject+Internal+IDecoratorProvider")]
    interface IDecoratorProvider, contract = IDecoratorProvider_Methods {
        methods {
            virtual(0) fn GetAllInstances(provider: __il::Gc<crate::Zenject::IProvider>, context: __il::Gc<crate::Zenject::InjectContext>, buffer: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>);
        }
    }
}

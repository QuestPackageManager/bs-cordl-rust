use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SubContainerPrefabBindingFinalizer")]
cordl_type! {
    #[il2cpp("Zenject", "SubContainerPrefabBindingFinalizer", feature = "Zenject+SubContainerPrefabBindingFinalizer")]
    class SubContainerPrefabBindingFinalizer: crate::Zenject::ProviderBindingFinalizer {
        fields {
            pub _subIdentifier: __il::Gc<__il::Il2CppObject>,
            pub _resolveAll: bool,
            pub _subContainerCreatorFactory: __il::Gc<crate::System::Func_2<__il::Gc<crate::Zenject::DiContainer>, __il::Gc<crate::Zenject::ISubContainerCreator>>>,
        }
        methods {
            inst fn FinalizeBindingConcrete(container: __il::Gc<crate::Zenject::DiContainer>, concreteTypes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Type>>>);
            inst fn FinalizeBindingSelf(container: __il::Gc<crate::Zenject::DiContainer>);
            ctor fn New(bindInfo: __il::Gc<crate::Zenject::BindInfo>, subIdentifier: __il::Gc<__il::Il2CppObject>, resolveAll: bool, subContainerCreatorFactory: __il::Gc<crate::System::Func_2<__il::Gc<crate::Zenject::DiContainer>, __il::Gc<crate::Zenject::ISubContainerCreator>>>);
            virtual(6) fn OnFinalizeBinding(container: __il::Gc<crate::Zenject::DiContainer>);
            inst fn _ctor(bindInfo: __il::Gc<crate::Zenject::BindInfo>, subIdentifier: __il::Gc<__il::Il2CppObject>, resolveAll: bool, subContainerCreatorFactory: __il::Gc<crate::System::Func_2<__il::Gc<crate::Zenject::DiContainer>, __il::Gc<crate::Zenject::ISubContainerCreator>>>) = ".ctor";
        }
    }
}

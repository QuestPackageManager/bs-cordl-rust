use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ISubContainerCreator")]
cordl_type! {
    #[il2cpp("Zenject", "ISubContainerCreator", feature = "Zenject+ISubContainerCreator")]
    interface ISubContainerCreator, contract = ISubContainerCreator_Methods {
        methods {
            virtual(0) fn CreateSubContainer(args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::Zenject::DiContainer>;
        }
    }
}

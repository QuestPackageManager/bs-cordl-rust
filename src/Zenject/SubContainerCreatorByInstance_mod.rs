use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SubContainerCreatorByInstance")]
cordl_type! {
    #[il2cpp("Zenject", "SubContainerCreatorByInstance", feature = "Zenject+SubContainerCreatorByInstance")]
    class SubContainerCreatorByInstance: __il::Il2CppObject {
        implements {
            crate::Zenject::ISubContainerCreator,
        }
        fields {
            pub _subcontainer: __il::Gc<crate::Zenject::DiContainer>,
        }
        methods {
            inst fn CreateSubContainer(args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::Zenject::DiContainer>;
            ctor fn New(subcontainer: __il::Gc<crate::Zenject::DiContainer>);
            inst fn _ctor(subcontainer: __il::Gc<crate::Zenject::DiContainer>) = ".ctor";
        }
    }
}

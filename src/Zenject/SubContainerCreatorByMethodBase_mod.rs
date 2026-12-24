use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SubContainerCreatorByMethodBase")]
cordl_type! {
    #[il2cpp("Zenject", "SubContainerCreatorByMethodBase", feature = "Zenject+SubContainerCreatorByMethodBase")]
    class SubContainerCreatorByMethodBase: __il::Il2CppObject, contract = SubContainerCreatorByMethodBase_Methods {
        implements {
            crate::Zenject::ISubContainerCreator,
        }
        fields {
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _containerBindInfo: __il::Gc<crate::Zenject::SubContainerCreatorBindInfo>,
        }
        methods {
            inst fn CreateEmptySubContainer() -> __il::Gc<crate::Zenject::DiContainer>;
            abstract(5) fn CreateSubContainer(args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::Zenject::DiContainer>;
            ctor fn New(container: __il::Gc<crate::Zenject::DiContainer>, containerBindInfo: __il::Gc<crate::Zenject::SubContainerCreatorBindInfo>);
            inst fn _ctor(container: __il::Gc<crate::Zenject::DiContainer>, containerBindInfo: __il::Gc<crate::Zenject::SubContainerCreatorBindInfo>) = ".ctor";
        }
    }
}

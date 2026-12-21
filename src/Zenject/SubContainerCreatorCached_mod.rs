use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SubContainerCreatorCached")]
cordl_type! {
    #[il2cpp("Zenject", "SubContainerCreatorCached", feature = "Zenject+SubContainerCreatorCached")]
    class SubContainerCreatorCached: __il::Il2CppObject {
        implements {
            crate::Zenject::ISubContainerCreator,
        }
        fields {
            pub _subCreator: __il::Gc<crate::Zenject::ISubContainerCreator>,
            pub _isLookingUp: bool,
            pub _subContainer: __il::Gc<crate::Zenject::DiContainer>,
        }
        methods {
            inst fn CreateSubContainer(args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::Zenject::DiContainer>;
            ctor fn New(subCreator: __il::Gc<crate::Zenject::ISubContainerCreator>);
            inst fn _ctor(subCreator: __il::Gc<crate::Zenject::ISubContainerCreator>) = ".ctor";
        }
    }
}

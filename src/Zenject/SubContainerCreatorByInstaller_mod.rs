use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SubContainerCreatorByInstaller")]
cordl_type! {
    #[il2cpp("Zenject", "SubContainerCreatorByInstaller", feature = "Zenject+SubContainerCreatorByInstaller")]
    class SubContainerCreatorByInstaller: __il::Il2CppObject {
        implements {
            crate::Zenject::ISubContainerCreator,
        }
        fields {
            pub _installerType: __il::Gc<crate::System::Type>,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _extraArgs: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>,
            pub _containerBindInfo: __il::Gc<crate::Zenject::SubContainerCreatorBindInfo>,
        }
        methods {
            inst fn CreateSubContainer(args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::Zenject::DiContainer>;
            ctor fn New_DiContainer_SubContainerCreatorBindInfo_Type1(container: __il::Gc<crate::Zenject::DiContainer>, containerBindInfo: __il::Gc<crate::Zenject::SubContainerCreatorBindInfo>, installerType: __il::Gc<crate::System::Type>);
            ctor fn New_IEnumerable_1_0(container: __il::Gc<crate::Zenject::DiContainer>, containerBindInfo: __il::Gc<crate::Zenject::SubContainerCreatorBindInfo>, installerType: __il::Gc<crate::System::Type>, extraArgs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::Zenject::TypeValuePair>>);
            inst fn _ctor_DiContainer_SubContainerCreatorBindInfo_Type1(container: __il::Gc<crate::Zenject::DiContainer>, containerBindInfo: __il::Gc<crate::Zenject::SubContainerCreatorBindInfo>, installerType: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn _ctor_IEnumerable_1_0(container: __il::Gc<crate::Zenject::DiContainer>, containerBindInfo: __il::Gc<crate::Zenject::SubContainerCreatorBindInfo>, installerType: __il::Gc<crate::System::Type>, extraArgs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::Zenject::TypeValuePair>>) = ".ctor";
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SubContainerDependencyProvider")]
cordl_type! {
    #[il2cpp("Zenject", "SubContainerDependencyProvider", feature = "Zenject+SubContainerDependencyProvider")]
    class SubContainerDependencyProvider: __il::Il2CppObject {
        implements {
            crate::Zenject::IProvider,
        }
        fields {
            pub _subContainerCreator: __il::Gc<crate::Zenject::ISubContainerCreator>,
            pub _dependencyType: __il::Gc<crate::System::Type>,
            pub _identifier: __il::Gc<__il::Il2CppObject>,
            pub _resolveAll: bool,
        }
        methods {
            inst fn CreateSubContext(parent: __il::Gc<crate::Zenject::InjectContext>, subContainer: __il::Gc<crate::Zenject::DiContainer>) -> __il::Gc<crate::Zenject::InjectContext>;
            inst fn GetAllInstancesWithInjectSplit(context: __il::Gc<crate::Zenject::InjectContext>, args: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, injectAction: __il::ByRefMut<__il::Gc<crate::System::Action>>, buffer: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>);
            inst fn GetInstanceType(context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::System::Type>;
            ctor fn New(dependencyType: __il::Gc<crate::System::Type>, identifier: __il::Gc<__il::Il2CppObject>, subContainerCreator: __il::Gc<crate::Zenject::ISubContainerCreator>, resolveAll: bool);
            inst fn _ctor(dependencyType: __il::Gc<crate::System::Type>, identifier: __il::Gc<__il::Il2CppObject>, subContainerCreator: __il::Gc<crate::Zenject::ISubContainerCreator>, resolveAll: bool) = ".ctor";
            inst fn get_IsCached() -> bool;
            inst fn get_TypeVariesBasedOnMemberType() -> bool;
        }
    }
}

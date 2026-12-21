use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+LazyInstanceInjector")]
cordl_type! {
    #[il2cpp("Zenject", "LazyInstanceInjector", feature = "Zenject+LazyInstanceInjector")]
    class LazyInstanceInjector: __il::Il2CppObject {
        fields {
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _instancesToInject: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppObject>>>,
        }
        methods {
            inst fn AddInstance(instance: __il::Gc<__il::Il2CppObject>);
            inst fn AddInstances(instances: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppObject>>>);
            inst fn LazyInject(instance: __il::Gc<__il::Il2CppObject>);
            inst fn LazyInjectAll();
            ctor fn New(container: __il::Gc<crate::Zenject::DiContainer>);
            inst fn _ctor(container: __il::Gc<crate::Zenject::DiContainer>) = ".ctor";
            inst fn get_Instances() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppObject>>>;
        }
    }
}

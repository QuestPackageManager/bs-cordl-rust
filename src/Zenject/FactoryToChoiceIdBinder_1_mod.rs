use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+FactoryToChoiceIdBinder_1")]
cordl_type! {
    #[il2cpp("Zenject", "FactoryToChoiceIdBinder`1", feature = "Zenject+FactoryToChoiceIdBinder_1")]
    class FactoryToChoiceIdBinder_1<TContract>: crate::Zenject::FactoryArgumentsToChoiceBinder_1<TContract> {
        methods {
            ctor fn New(container: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>);
            inst fn WithId(identifier: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Zenject::FactoryArgumentsToChoiceBinder_1<TContract>>;
            inst fn _ctor(container: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>) = ".ctor";
        }
    }
}

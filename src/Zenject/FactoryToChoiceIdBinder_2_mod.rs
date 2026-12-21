use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+FactoryToChoiceIdBinder_2")]
cordl_type! {
    #[il2cpp("Zenject", "FactoryToChoiceIdBinder`2", feature = "Zenject+FactoryToChoiceIdBinder_2")]
    class FactoryToChoiceIdBinder_2<TParam1, TContract>: crate::Zenject::FactoryArgumentsToChoiceBinder_2<TParam1, TContract> {
        methods {
            ctor fn New(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>);
            inst fn WithId(identifier: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Zenject::FactoryArgumentsToChoiceBinder_2<TParam1, TContract>>;
            inst fn _ctor(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>) = ".ctor";
        }
    }
}

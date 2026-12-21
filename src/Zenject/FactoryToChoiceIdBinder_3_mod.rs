use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+FactoryToChoiceIdBinder_3")]
cordl_type! {
    #[il2cpp("Zenject", "FactoryToChoiceIdBinder`3", feature = "Zenject+FactoryToChoiceIdBinder_3")]
    class FactoryToChoiceIdBinder_3<TParam1, TParam2, TContract>: crate::Zenject::FactoryArgumentsToChoiceBinder_3<TParam1, TParam2, TContract> {
        methods {
            ctor fn New(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>);
            inst fn WithId(identifier: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Zenject::FactoryArgumentsToChoiceBinder_3<TParam1, TParam2, TContract>>;
            inst fn _ctor(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>) = ".ctor";
        }
    }
}

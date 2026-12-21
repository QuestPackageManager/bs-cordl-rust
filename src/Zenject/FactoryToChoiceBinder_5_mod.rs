use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+FactoryToChoiceBinder_5")]
cordl_type! {
    #[il2cpp("Zenject", "FactoryToChoiceBinder`5", feature = "Zenject+FactoryToChoiceBinder_5")]
    class FactoryToChoiceBinder_5<TParam1, TParam2, TParam3, TParam4, TContract>: crate::Zenject::FactoryFromBinder_5<TParam1, TParam2, TParam3, TParam4, TContract> {
        methods {
            ctor fn New(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>);
            inst fn To<TConcrete>() -> __il::Gc<crate::Zenject::FactoryFromBinder_5<TParam1, TParam2, TParam3, TParam4, TConcrete>>;
            inst fn ToSelf() -> __il::Gc<crate::Zenject::FactoryFromBinder_5<TParam1, TParam2, TParam3, TParam4, TContract>>;
            inst fn _ctor(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>) = ".ctor";
        }
    }
}

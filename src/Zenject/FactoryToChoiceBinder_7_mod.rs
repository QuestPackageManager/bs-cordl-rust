use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+FactoryToChoiceBinder_7")]
cordl_type! {
    #[il2cpp("Zenject", "FactoryToChoiceBinder`7", feature = "Zenject+FactoryToChoiceBinder_7")]
    class FactoryToChoiceBinder_7<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TContract>: crate::Zenject::FactoryFromBinder_7<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TContract> {
        methods {
            ctor fn New(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>);
            inst fn To<TConcrete>() -> __il::Gc<crate::Zenject::FactoryFromBinder_7<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TConcrete>>;
            inst fn ToSelf() -> __il::Gc<crate::Zenject::FactoryFromBinder_7<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TContract>>;
            inst fn _ctor(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>) = ".ctor";
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+FactoryToChoiceBinder_3")]
cordl_type! {
    #[il2cpp("Zenject", "FactoryToChoiceBinder`3", feature = "Zenject+FactoryToChoiceBinder_3")]
    class FactoryToChoiceBinder_3<TParam1, TParam2, TContract>: crate::Zenject::FactoryFromBinder_3<TParam1, TParam2, TContract> {
        methods {
            ctor fn New(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>);
            inst fn To<TConcrete>() -> __il::Gc<crate::Zenject::FactoryFromBinder_3<TParam1, TParam2, TConcrete>>;
            inst fn ToSelf() -> __il::Gc<crate::Zenject::FactoryFromBinder_3<TParam1, TParam2, TContract>>;
            inst fn _ctor(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>) = ".ctor";
        }
    }
}

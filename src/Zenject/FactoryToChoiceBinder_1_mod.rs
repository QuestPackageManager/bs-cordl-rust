use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+FactoryToChoiceBinder_1")]
cordl_type! {
    #[il2cpp("Zenject", "FactoryToChoiceBinder`1", feature = "Zenject+FactoryToChoiceBinder_1")]
    class FactoryToChoiceBinder_1<TContract>: crate::Zenject::FactoryFromBinder_1<TContract> {
        methods {
            ctor fn New(container: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>);
            inst fn ToSelf() -> __il::Gc<crate::Zenject::FactoryFromBinder_1<TContract>>;
            inst fn To_1<TConcrete>() -> __il::Gc<crate::Zenject::FactoryFromBinder_1<TConcrete>> = "To";
            inst fn To_Type0(concreteType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Zenject::FactoryFromBinderUntyped> = "To";
            inst fn _ctor(container: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>) = ".ctor";
        }
    }
}

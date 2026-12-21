use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+FactoryFromBinderUntyped")]
cordl_type! {
    #[il2cpp("Zenject", "FactoryFromBinderUntyped", feature = "Zenject+FactoryFromBinderUntyped")]
    class FactoryFromBinderUntyped: crate::Zenject::FactoryFromBinderBase {
        methods {
            ctor fn New(bindContainer: __il::Gc<crate::Zenject::DiContainer>, contractType: __il::Gc<crate::System::Type>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>);
            inst fn _ctor(bindContainer: __il::Gc<crate::Zenject::DiContainer>, contractType: __il::Gc<crate::System::Type>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>) = ".ctor";
        }
    }
}

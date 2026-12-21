use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ConcreteIdBinderGeneric_1")]
cordl_type! {
    #[il2cpp("Zenject", "ConcreteIdBinderGeneric`1", feature = "Zenject+ConcreteIdBinderGeneric_1")]
    class ConcreteIdBinderGeneric_1<TContract>: crate::Zenject::ConcreteBinderGeneric_1<TContract> {
        methods {
            ctor fn New(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, bindStatement: __il::Gc<crate::Zenject::BindStatement>);
            inst fn WithId(identifier: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Zenject::ConcreteBinderGeneric_1<TContract>>;
            inst fn _ctor(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, bindStatement: __il::Gc<crate::Zenject::BindStatement>) = ".ctor";
        }
    }
}

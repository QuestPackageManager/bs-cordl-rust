use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ConcreteIdBinderNonGeneric")]
cordl_type! {
    #[il2cpp("Zenject", "ConcreteIdBinderNonGeneric", feature = "Zenject+ConcreteIdBinderNonGeneric")]
    class ConcreteIdBinderNonGeneric: crate::Zenject::ConcreteBinderNonGeneric {
        methods {
            ctor fn New(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, bindStatement: __il::Gc<crate::Zenject::BindStatement>);
            inst fn WithId(identifier: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Zenject::ConcreteBinderNonGeneric>;
            inst fn _ctor(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, bindStatement: __il::Gc<crate::Zenject::BindStatement>) = ".ctor";
        }
    }
}

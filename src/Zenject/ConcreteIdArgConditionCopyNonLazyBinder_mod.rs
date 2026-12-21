use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ConcreteIdArgConditionCopyNonLazyBinder")]
cordl_type! {
    #[il2cpp("Zenject", "ConcreteIdArgConditionCopyNonLazyBinder", feature = "Zenject+ConcreteIdArgConditionCopyNonLazyBinder")]
    class ConcreteIdArgConditionCopyNonLazyBinder: crate::Zenject::ArgConditionCopyNonLazyBinder {
        methods {
            ctor fn New(bindInfo: __il::Gc<crate::Zenject::BindInfo>);
            inst fn WithConcreteId(id: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Zenject::ArgConditionCopyNonLazyBinder>;
            inst fn _ctor(bindInfo: __il::Gc<crate::Zenject::BindInfo>) = ".ctor";
        }
    }
}

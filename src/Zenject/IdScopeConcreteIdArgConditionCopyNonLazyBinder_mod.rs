use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IdScopeConcreteIdArgConditionCopyNonLazyBinder")]
cordl_type! {
    #[il2cpp("Zenject", "IdScopeConcreteIdArgConditionCopyNonLazyBinder", feature = "Zenject+IdScopeConcreteIdArgConditionCopyNonLazyBinder")]
    class IdScopeConcreteIdArgConditionCopyNonLazyBinder: crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder {
        methods {
            ctor fn New(bindInfo: __il::Gc<crate::Zenject::BindInfo>);
            inst fn WithId(identifier: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn _ctor(bindInfo: __il::Gc<crate::Zenject::BindInfo>) = ".ctor";
        }
    }
}

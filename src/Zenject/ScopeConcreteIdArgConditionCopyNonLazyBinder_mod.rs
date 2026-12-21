use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ScopeConcreteIdArgConditionCopyNonLazyBinder")]
cordl_type! {
    #[il2cpp("Zenject", "ScopeConcreteIdArgConditionCopyNonLazyBinder", feature = "Zenject+ScopeConcreteIdArgConditionCopyNonLazyBinder")]
    class ScopeConcreteIdArgConditionCopyNonLazyBinder: crate::Zenject::ConcreteIdArgConditionCopyNonLazyBinder {
        methods {
            inst fn AsCached() -> __il::Gc<crate::Zenject::ConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn AsSingle() -> __il::Gc<crate::Zenject::ConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn AsTransient() -> __il::Gc<crate::Zenject::ConcreteIdArgConditionCopyNonLazyBinder>;
            ctor fn New(bindInfo: __il::Gc<crate::Zenject::BindInfo>);
            inst fn _ctor(bindInfo: __il::Gc<crate::Zenject::BindInfo>) = ".ctor";
        }
    }
}

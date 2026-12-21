use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+WithKernelScopeConcreteIdArgConditionCopyNonLazyBinder")]
cordl_type! {
    #[il2cpp("Zenject", "WithKernelScopeConcreteIdArgConditionCopyNonLazyBinder", feature = "Zenject+WithKernelScopeConcreteIdArgConditionCopyNonLazyBinder")]
    class WithKernelScopeConcreteIdArgConditionCopyNonLazyBinder: crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder {
        fields {
            pub _subContainerBindInfo: __il::Gc<crate::Zenject::SubContainerCreatorBindInfo>,
        }
        methods {
            ctor fn New(subContainerBindInfo: __il::Gc<crate::Zenject::SubContainerCreatorBindInfo>, bindInfo: __il::Gc<crate::Zenject::BindInfo>);
            inst fn WithKernel_0() -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "WithKernel";
            inst fn WithKernel_1<TKernel>() -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "WithKernel";
            inst fn _ctor(subContainerBindInfo: __il::Gc<crate::Zenject::SubContainerCreatorBindInfo>, bindInfo: __il::Gc<crate::Zenject::BindInfo>) = ".ctor";
        }
    }
}

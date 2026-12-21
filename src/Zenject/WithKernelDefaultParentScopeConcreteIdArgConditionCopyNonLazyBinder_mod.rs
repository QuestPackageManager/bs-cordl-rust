use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_Zenject+WithKernelDefaultParentScopeConcreteIdArgConditionCopyNonLazyBinder"
)]
cordl_type! {
    #[il2cpp("Zenject", "WithKernelDefaultParentScopeConcreteIdArgConditionCopyNonLazyBinder", feature = "Zenject+WithKernelDefaultParentScopeConcreteIdArgConditionCopyNonLazyBinder")]
    class WithKernelDefaultParentScopeConcreteIdArgConditionCopyNonLazyBinder: crate::Zenject::DefaultParentScopeConcreteIdArgConditionCopyNonLazyBinder {
        methods {
            ctor fn New(subContainerBindInfo: __il::Gc<crate::Zenject::SubContainerCreatorBindInfo>, bindInfo: __il::Gc<crate::Zenject::BindInfo>);
            inst fn WithKernel_0() -> __il::Gc<crate::Zenject::DefaultParentScopeConcreteIdArgConditionCopyNonLazyBinder> = "WithKernel";
            inst fn WithKernel_1<TKernel>() -> __il::Gc<crate::Zenject::DefaultParentScopeConcreteIdArgConditionCopyNonLazyBinder> = "WithKernel";
            inst fn _ctor(subContainerBindInfo: __il::Gc<crate::Zenject::SubContainerCreatorBindInfo>, bindInfo: __il::Gc<crate::Zenject::BindInfo>) = ".ctor";
        }
    }
}

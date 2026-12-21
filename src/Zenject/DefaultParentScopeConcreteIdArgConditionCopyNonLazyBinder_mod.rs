use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+DefaultParentScopeConcreteIdArgConditionCopyNonLazyBinder")]
cordl_type! {
    #[il2cpp("Zenject", "DefaultParentScopeConcreteIdArgConditionCopyNonLazyBinder", feature = "Zenject+DefaultParentScopeConcreteIdArgConditionCopyNonLazyBinder")]
    class DefaultParentScopeConcreteIdArgConditionCopyNonLazyBinder: crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder {
        fields {
            pub _SubContainerCreatorBindInfo_k__BackingField: __il::Gc<crate::Zenject::SubContainerCreatorBindInfo>,
        }
        methods {
            ctor fn New(subContainerBindInfo: __il::Gc<crate::Zenject::SubContainerCreatorBindInfo>, bindInfo: __il::Gc<crate::Zenject::BindInfo>);
            inst fn WithDefaultGameObjectParent(defaultParentName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn _ctor(subContainerBindInfo: __il::Gc<crate::Zenject::SubContainerCreatorBindInfo>, bindInfo: __il::Gc<crate::Zenject::BindInfo>) = ".ctor";
            inst fn get_SubContainerCreatorBindInfo() -> __il::Gc<crate::Zenject::SubContainerCreatorBindInfo>;
            inst fn set_SubContainerCreatorBindInfo(value: __il::Gc<crate::Zenject::SubContainerCreatorBindInfo>);
        }
    }
}

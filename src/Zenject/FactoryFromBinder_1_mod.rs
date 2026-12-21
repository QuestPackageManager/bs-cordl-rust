use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+FactoryFromBinder_1")]
cordl_type! {
    #[il2cpp("Zenject", "FactoryFromBinder`1", feature = "Zenject+FactoryFromBinder_1")]
    class FactoryFromBinder_1<TContract>: crate::Zenject::FactoryFromBinderBase {
        methods {
            inst fn FromComponentInHierarchy(includeInactive: bool) -> __il::Gc<crate::Zenject::ConditionCopyNonLazyBinder>;
            inst fn FromFactory<TSubFactory>() -> __il::Gc<crate::Zenject::ArgConditionCopyNonLazyBinder>;
            inst fn FromMethod(method: __il::Gc<crate::System::Func_2<__il::Gc<crate::Zenject::DiContainer>, TContract>>) -> __il::Gc<crate::Zenject::ConditionCopyNonLazyBinder>;
            inst fn FromResolveGetter_Func_2_0<TObj>(method: __il::Gc<crate::System::Func_2<TObj, TContract>>) -> __il::Gc<crate::Zenject::ConditionCopyNonLazyBinder> = "FromResolveGetter";
            inst fn FromResolveGetter_Il2CppObject_Func_2_1<TObj>(subIdentifier: __il::Gc<__il::Il2CppObject>, method: __il::Gc<crate::System::Func_2<TObj, TContract>>) -> __il::Gc<crate::Zenject::ConditionCopyNonLazyBinder> = "FromResolveGetter";
            inst fn FromResolveGetter_Il2CppObject_Func_2_InjectSources2<TObj>(subIdentifier: __il::Gc<__il::Il2CppObject>, method: __il::Gc<crate::System::Func_2<TObj, TContract>>, source: crate::Zenject::InjectSources) -> __il::Gc<crate::Zenject::ConditionCopyNonLazyBinder> = "FromResolveGetter";
            inst fn FromSubContainerResolve_0() -> __il::Gc<crate::Zenject::FactorySubContainerBinder_1<TContract>> = "FromSubContainerResolve";
            inst fn FromSubContainerResolve_Il2CppObject1(subIdentifier: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Zenject::FactorySubContainerBinder_1<TContract>> = "FromSubContainerResolve";
            ctor fn New(container: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>);
            inst fn _ctor(container: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>) = ".ctor";
        }
    }
}

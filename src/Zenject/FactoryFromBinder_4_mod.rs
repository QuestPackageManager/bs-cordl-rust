use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+FactoryFromBinder_4")]
cordl_type! {
    #[il2cpp("Zenject", "FactoryFromBinder`4", feature = "Zenject+FactoryFromBinder_4")]
    class FactoryFromBinder_4<TParam1, TParam2, TParam3, TContract>: crate::Zenject::FactoryFromBinderBase {
        methods {
            inst fn FromFactory<TSubFactory>() -> __il::Gc<crate::Zenject::ConditionCopyNonLazyBinder>;
            inst fn FromMethod(method: __il::Gc<crate::System::Func_5<__il::Gc<crate::Zenject::DiContainer>, TParam1, TParam2, TParam3, TContract>>) -> __il::Gc<crate::Zenject::ConditionCopyNonLazyBinder>;
            inst fn FromSubContainerResolve_0() -> __il::Gc<crate::Zenject::FactorySubContainerBinder_4<TParam1, TParam2, TParam3, TContract>> = "FromSubContainerResolve";
            inst fn FromSubContainerResolve_Il2CppObject1(subIdentifier: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Zenject::FactorySubContainerBinder_4<TParam1, TParam2, TParam3, TContract>> = "FromSubContainerResolve";
            ctor fn New(container: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>);
            inst fn _ctor(container: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>) = ".ctor";
        }
    }
}

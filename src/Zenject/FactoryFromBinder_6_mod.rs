use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+FactoryFromBinder_6")]
cordl_type! {
    #[il2cpp("Zenject", "FactoryFromBinder`6", feature = "Zenject+FactoryFromBinder_6")]
    class FactoryFromBinder_6<TParam1, TParam2, TParam3, TParam4, TParam5, TContract>: crate::Zenject::FactoryFromBinderBase {
        methods {
            inst fn FromFactory<TSubFactory>() -> __il::Gc<crate::Zenject::ConditionCopyNonLazyBinder>;
            inst fn FromMethod(method: __il::Gc<crate::System::Func_7<__il::Gc<crate::Zenject::DiContainer>, TParam1, TParam2, TParam3, TParam4, TParam5, TContract>>) -> __il::Gc<crate::Zenject::ConditionCopyNonLazyBinder>;
            inst fn FromSubContainerResolve_0() -> __il::Gc<crate::Zenject::FactorySubContainerBinder_6<TParam1, TParam2, TParam3, TParam4, TParam5, TContract>> = "FromSubContainerResolve";
            inst fn FromSubContainerResolve_Il2CppObject1(subIdentifier: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Zenject::FactorySubContainerBinder_6<TParam1, TParam2, TParam3, TParam4, TParam5, TContract>> = "FromSubContainerResolve";
            ctor fn New(container: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>);
            inst fn _ctor(container: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>) = ".ctor";
        }
    }
}

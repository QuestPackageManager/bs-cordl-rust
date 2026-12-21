use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+FactoryFromBinder_11")]
cordl_type! {
    #[il2cpp("Zenject", "FactoryFromBinder`11", feature = "Zenject+FactoryFromBinder_11")]
    class FactoryFromBinder_11<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TParam7, TParam8, TParam9, TParam10, TContract>: crate::Zenject::FactoryFromBinderBase {
        methods {
            inst fn FromFactory<TSubFactory>() -> __il::Gc<crate::Zenject::ConditionCopyNonLazyBinder>;
            inst fn FromIFactory(factoryBindGenerator: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::ConcreteBinderGeneric_1<__il::Gc<crate::Zenject::IFactory_11<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TParam7, TParam8, TParam9, TParam10, TContract>>>>>>) -> __il::Gc<crate::Zenject::ArgConditionCopyNonLazyBinder>;
            inst fn FromMethod(method: __il::Gc<crate::System::Func_12<__il::Gc<crate::Zenject::DiContainer>, TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TParam7, TParam8, TParam9, TParam10, TContract>>) -> __il::Gc<crate::Zenject::ConditionCopyNonLazyBinder>;
            inst fn FromSubContainerResolve_0() -> __il::Gc<crate::Zenject::FactorySubContainerBinder_11<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TParam7, TParam8, TParam9, TParam10, TContract>> = "FromSubContainerResolve";
            inst fn FromSubContainerResolve_Il2CppObject1(subIdentifier: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Zenject::FactorySubContainerBinder_11<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TParam7, TParam8, TParam9, TParam10, TContract>> = "FromSubContainerResolve";
            ctor fn New(container: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>);
            inst fn _ctor(container: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>) = ".ctor";
        }
    }
}

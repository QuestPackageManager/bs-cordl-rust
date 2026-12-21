use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+FromBinderGeneric_1")]
cordl_type! {
    #[il2cpp("Zenject", "FromBinderGeneric`1", feature = "Zenject+FromBinderGeneric_1")]
    class FromBinderGeneric_1<TContract>: crate::Zenject::FromBinder {
        methods {
            inst fn FromComponentsInChildren_Func_2__cordl_bool0(predicate: __il::Gc<crate::System::Func_2<TContract, bool>>, includeInactive: bool) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromComponentsInChildren";
            inst fn FromComponentsInChildren__cordl_bool_Func_2__cordl_bool1(excludeSelf: bool, predicate: __il::Gc<crate::System::Func_2<TContract, bool>>, includeInactive: bool) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromComponentsInChildren";
            inst fn FromComponentsInHierarchy(predicate: __il::Gc<crate::System::Func_2<TContract, bool>>, includeInactive: bool) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromFactory<TFactory>() -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromIFactory(factoryBindGenerator: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::ConcreteBinderGeneric_1<__il::Gc<crate::Zenject::IFactory_1<TContract>>>>>>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromInstance(instance: TContract) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromMethodMultiple(method: __il::Gc<crate::System::Func_2<__il::Gc<crate::Zenject::InjectContext>, __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TContract>>>>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromMethod_Func_1_0(method: __il::Gc<crate::System::Func_1<TContract>>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromMethod";
            inst fn FromMethod_Func_2_1(method: __il::Gc<crate::System::Func_2<__il::Gc<crate::Zenject::InjectContext>, TContract>>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromMethod";
            inst fn FromResolveAllGetter_Func_2_0<TObj>(method: __il::Gc<crate::System::Func_2<TObj, TContract>>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromResolveAllGetter";
            inst fn FromResolveAllGetter_Il2CppObject_Func_2_1<TObj>(identifier: __il::Gc<__il::Il2CppObject>, method: __il::Gc<crate::System::Func_2<TObj, TContract>>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromResolveAllGetter";
            inst fn FromResolveAllGetter_Il2CppObject_Func_2_InjectSources2<TObj>(identifier: __il::Gc<__il::Il2CppObject>, method: __il::Gc<crate::System::Func_2<TObj, TContract>>, source: crate::Zenject::InjectSources) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromResolveAllGetter";
            inst fn FromResolveGetter_Func_2_0<TObj>(method: __il::Gc<crate::System::Func_2<TObj, TContract>>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromResolveGetter";
            inst fn FromResolveGetter_Il2CppObject_Func_2_1<TObj>(identifier: __il::Gc<__il::Il2CppObject>, method: __il::Gc<crate::System::Func_2<TObj, TContract>>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromResolveGetter";
            inst fn FromResolveGetter_Il2CppObject_Func_2_InjectSources2<TObj>(identifier: __il::Gc<__il::Il2CppObject>, method: __il::Gc<crate::System::Func_2<TObj, TContract>>, source: crate::Zenject::InjectSources) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromResolveGetter";
            ctor fn New(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, bindStatement: __il::Gc<crate::Zenject::BindStatement>);
            inst fn _ctor(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, bindStatement: __il::Gc<crate::Zenject::BindStatement>) = ".ctor";
        }
    }
}

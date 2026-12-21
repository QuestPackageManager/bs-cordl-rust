use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+FromBinderNonGeneric")]
cordl_type! {
    #[il2cpp("Zenject", "FromBinderNonGeneric", feature = "Zenject+FromBinderNonGeneric")]
    class FromBinderNonGeneric: crate::Zenject::FromBinder {
        methods {
            inst fn FromComponentsInChildren_Func_2__cordl_bool0(predicate: __il::Gc<crate::System::Func_2<__il::Gc<crate::UnityEngine::Component>, bool>>, includeInactive: bool) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromComponentsInChildren";
            inst fn FromComponentsInChildren__cordl_bool_Func_2__cordl_bool1(excludeSelf: bool, predicate: __il::Gc<crate::System::Func_2<__il::Gc<crate::UnityEngine::Component>, bool>>, includeInactive: bool) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromComponentsInChildren";
            inst fn FromComponentsInHierarchy(predicate: __il::Gc<crate::System::Func_2<__il::Gc<crate::UnityEngine::Component>, bool>>, includeInactive: bool) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromFactory<TConcrete, TFactory>() -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromIFactory<TContract>(factoryBindGenerator: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::ConcreteBinderGeneric_1<__il::Gc<crate::Zenject::IFactory_1<TContract>>>>>>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromInstance(instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromMethod<TConcrete>(method: __il::Gc<crate::System::Func_2<__il::Gc<crate::Zenject::InjectContext>, TConcrete>>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromMethodMultiple<TConcrete>(method: __il::Gc<crate::System::Func_2<__il::Gc<crate::Zenject::InjectContext>, __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TConcrete>>>>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromResolveAllGetter_Func_2_0<TObj, TContract>(method: __il::Gc<crate::System::Func_2<TObj, TContract>>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromResolveAllGetter";
            inst fn FromResolveAllGetter_Il2CppObject_Func_2_1<TObj, TContract>(identifier: __il::Gc<__il::Il2CppObject>, method: __il::Gc<crate::System::Func_2<TObj, TContract>>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromResolveAllGetter";
            inst fn FromResolveAllGetter_Il2CppObject_Func_2_InjectSources2<TObj, TContract>(identifier: __il::Gc<__il::Il2CppObject>, method: __il::Gc<crate::System::Func_2<TObj, TContract>>, source: crate::Zenject::InjectSources) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromResolveAllGetter";
            inst fn FromResolveGetter_Func_2_0<TObj, TContract>(method: __il::Gc<crate::System::Func_2<TObj, TContract>>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromResolveGetter";
            inst fn FromResolveGetter_Il2CppObject_Func_2_1<TObj, TContract>(identifier: __il::Gc<__il::Il2CppObject>, method: __il::Gc<crate::System::Func_2<TObj, TContract>>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromResolveGetter";
            inst fn FromResolveGetter_Il2CppObject_Func_2_InjectSources2<TObj, TContract>(identifier: __il::Gc<__il::Il2CppObject>, method: __il::Gc<crate::System::Func_2<TObj, TContract>>, source: crate::Zenject::InjectSources) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromResolveGetter";
            ctor fn New(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, bindStatement: __il::Gc<crate::Zenject::BindStatement>);
            inst fn _ctor(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, bindStatement: __il::Gc<crate::Zenject::BindStatement>) = ".ctor";
        }
    }
}

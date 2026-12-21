use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+FactoryFromBinderBase")]
cordl_type! {
    #[il2cpp("Zenject", "FactoryFromBinderBase", feature = "Zenject+FactoryFromBinderBase")]
    class FactoryFromBinderBase: crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder {
        fields {
            pub _BindContainer_k__BackingField: __il::Gc<crate::Zenject::DiContainer>,
            pub _FactoryBindInfo_k__BackingField: __il::Gc<crate::Zenject::FactoryBindInfo>,
            pub _ContractType_k__BackingField: __il::Gc<crate::System::Type>,
        }
        methods {
            inst fn CreateIFactoryBinder<T>(factoryId: __il::ByRefMut<crate::System::Guid>) -> __il::Gc<crate::Zenject::ConcreteBinderGeneric_1<T>>;
            inst fn FromComponentInNewPrefab(prefab: __il::Gc<crate::UnityEngine::Object>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromComponentInNewPrefabResource(resourcePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromComponentOnRoot() -> __il::Gc<crate::Zenject::ConditionCopyNonLazyBinder>;
            inst fn FromComponentOn_Func_2_1(gameObjectGetter: __il::Gc<crate::System::Func_2<__il::Gc<crate::Zenject::InjectContext>, __il::Gc<crate::UnityEngine::GameObject>>>) -> __il::Gc<crate::Zenject::ConditionCopyNonLazyBinder> = "FromComponentOn";
            inst fn FromComponentOn_GameObject0(gameObject: __il::Gc<crate::UnityEngine::GameObject>) -> __il::Gc<crate::Zenject::ConditionCopyNonLazyBinder> = "FromComponentOn";
            inst fn FromInstance(instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Zenject::ConditionCopyNonLazyBinder>;
            inst fn FromNew() -> __il::Gc<crate::Zenject::ConditionCopyNonLazyBinder>;
            inst fn FromNewComponentOnNewPrefab(prefab: __il::Gc<crate::UnityEngine::Object>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromNewComponentOnNewPrefabResource(resourcePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromNewComponentOn_Func_2_1(gameObjectGetter: __il::Gc<crate::System::Func_2<__il::Gc<crate::Zenject::InjectContext>, __il::Gc<crate::UnityEngine::GameObject>>>) -> __il::Gc<crate::Zenject::ConditionCopyNonLazyBinder> = "FromNewComponentOn";
            inst fn FromNewComponentOn_GameObject0(gameObject: __il::Gc<crate::UnityEngine::GameObject>) -> __il::Gc<crate::Zenject::ConditionCopyNonLazyBinder> = "FromNewComponentOn";
            inst fn FromNewScriptableObjectResource(resourcePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Zenject::ConditionCopyNonLazyBinder>;
            inst fn FromResolve_0() -> __il::Gc<crate::Zenject::ConditionCopyNonLazyBinder> = "FromResolve";
            inst fn FromResolve_Il2CppObject1(subIdentifier: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Zenject::ConditionCopyNonLazyBinder> = "FromResolve";
            inst fn FromResource(resourcePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Zenject::ConditionCopyNonLazyBinder>;
            inst fn FromScriptableObjectResource(resourcePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Zenject::ConditionCopyNonLazyBinder>;
            ctor fn New(bindContainer: __il::Gc<crate::Zenject::DiContainer>, contractType: __il::Gc<crate::System::Type>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>);
            inst fn _FromComponentOnRoot_b__25_0(ctx: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::UnityEngine::GameObject> = "<FromComponentOnRoot>b__25_0";
            inst fn __ctor_b__0_0(container: __il::Gc<crate::Zenject::DiContainer>) -> __il::Gc<crate::Zenject::IProvider> = "<.ctor>b__0_0";
            inst fn _ctor(bindContainer: __il::Gc<crate::Zenject::DiContainer>, contractType: __il::Gc<crate::System::Type>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>) = ".ctor";
            inst fn get_AllParentTypes() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>;
            inst fn get_BindContainer() -> __il::Gc<crate::Zenject::DiContainer>;
            inst fn get_ContractType() -> __il::Gc<crate::System::Type>;
            inst fn get_FactoryBindInfo() -> __il::Gc<crate::Zenject::FactoryBindInfo>;
            inst fn get_ProviderFunc() -> __il::Gc<crate::System::Func_2<__il::Gc<crate::Zenject::DiContainer>, __il::Gc<crate::Zenject::IProvider>>>;
            inst fn set_BindContainer(value: __il::Gc<crate::Zenject::DiContainer>);
            inst fn set_ContractType(value: __il::Gc<crate::System::Type>);
            inst fn set_FactoryBindInfo(value: __il::Gc<crate::Zenject::FactoryBindInfo>);
            inst fn set_ProviderFunc(value: __il::Gc<crate::System::Func_2<__il::Gc<crate::Zenject::DiContainer>, __il::Gc<crate::Zenject::IProvider>>>);
        }
    }
}

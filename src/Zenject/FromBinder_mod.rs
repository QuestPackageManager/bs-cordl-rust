use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+FromBinder")]
cordl_type! {
    #[il2cpp("Zenject", "FromBinder", feature = "Zenject+FromBinder")]
    class FromBinder: crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder, contract = FromBinder_Methods {
        fields {
            pub _BindContainer_k__BackingField: __il::Gc<crate::Zenject::DiContainer>,
            pub _BindStatement_k__BackingField: __il::Gc<crate::Zenject::BindStatement>,
        }
        methods {
            inst fn FromComponentInChildren(includeInactive: bool) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromComponentInHierarchy(includeInactive: bool) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromComponentInNewPrefabResource_GameObjectCreationParameters1(resourcePath: __il::Gc<__il::Il2CppString>, gameObjectInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromComponentInNewPrefabResource";
            inst fn FromComponentInNewPrefabResource_Il2CppString0(resourcePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromComponentInNewPrefabResource";
            inst fn FromComponentInNewPrefab_GameObjectCreationParameters1(prefab: __il::Gc<crate::UnityEngine::Object>, gameObjectInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromComponentInNewPrefab";
            inst fn FromComponentInNewPrefab_Object0(prefab: __il::Gc<crate::UnityEngine::Object>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromComponentInNewPrefab";
            inst fn FromComponentInParents(excludeSelf: bool, includeInactive: bool) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromComponentOnRoot() -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromComponentOn_Func_2_1(gameObjectGetter: __il::Gc<crate::System::Func_2<__il::Gc<crate::Zenject::InjectContext>, __il::Gc<crate::UnityEngine::GameObject>>>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromComponentOn";
            inst fn FromComponentOn_GameObject0(gameObject: __il::Gc<crate::UnityEngine::GameObject>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromComponentOn";
            inst fn FromComponentSibling() -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromComponentsInChildrenBase(excludeSelf: bool, predicate: __il::Gc<crate::System::Func_2<__il::Gc<crate::UnityEngine::Component>, bool>>, includeInactive: bool) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromComponentsInHierarchyBase(predicate: __il::Gc<crate::System::Func_2<__il::Gc<crate::UnityEngine::Component>, bool>>, includeInactive: bool) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromComponentsInNewPrefabResource_GameObjectCreationParameters1(resourcePath: __il::Gc<__il::Il2CppString>, gameObjectInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromComponentsInNewPrefabResource";
            inst fn FromComponentsInNewPrefabResource_Il2CppString0(resourcePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromComponentsInNewPrefabResource";
            inst fn FromComponentsInNewPrefab_GameObjectCreationParameters1(prefab: __il::Gc<crate::UnityEngine::Object>, gameObjectInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromComponentsInNewPrefab";
            inst fn FromComponentsInNewPrefab_Object0(prefab: __il::Gc<crate::UnityEngine::Object>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromComponentsInNewPrefab";
            inst fn FromComponentsInParents(excludeSelf: bool, includeInactive: bool) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromComponentsOnRoot() -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromComponentsOn_Func_2_1(gameObjectGetter: __il::Gc<crate::System::Func_2<__il::Gc<crate::Zenject::InjectContext>, __il::Gc<crate::UnityEngine::GameObject>>>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromComponentsOn";
            inst fn FromComponentsOn_GameObject0(gameObject: __il::Gc<crate::UnityEngine::GameObject>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromComponentsOn";
            inst fn FromComponentsSibling() -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromIFactoryBase<TContract>(factoryBindGenerator: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::ConcreteBinderGeneric_1<__il::Gc<crate::Zenject::IFactory_1<TContract>>>>>>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromInstanceBase(instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromMethodBase<TConcrete>(method: __il::Gc<crate::System::Func_2<__il::Gc<crate::Zenject::InjectContext>, TConcrete>>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromMethodMultipleBase<TConcrete>(method: __il::Gc<crate::System::Func_2<__il::Gc<crate::Zenject::InjectContext>, __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TConcrete>>>>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromMethodMultipleUntyped(method: __il::Gc<crate::System::Func_2<__il::Gc<crate::Zenject::InjectContext>, __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppObject>>>>>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromMethodUntyped(method: __il::Gc<crate::System::Func_2<__il::Gc<crate::Zenject::InjectContext>, __il::Gc<__il::Il2CppObject>>>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromNew() -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromNewComponentOnNewGameObject_0() -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromNewComponentOnNewGameObject";
            inst fn FromNewComponentOnNewGameObject_GameObjectCreationParameters1(gameObjectInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromNewComponentOnNewGameObject";
            inst fn FromNewComponentOnNewPrefabResource_GameObjectCreationParameters1(resourcePath: __il::Gc<__il::Il2CppString>, gameObjectInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromNewComponentOnNewPrefabResource";
            inst fn FromNewComponentOnNewPrefabResource_Il2CppString0(resourcePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromNewComponentOnNewPrefabResource";
            inst fn FromNewComponentOnNewPrefab_GameObjectCreationParameters1(prefab: __il::Gc<crate::UnityEngine::Object>, gameObjectInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromNewComponentOnNewPrefab";
            inst fn FromNewComponentOnNewPrefab_Object0(prefab: __il::Gc<crate::UnityEngine::Object>) -> __il::Gc<crate::Zenject::NameTransformScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromNewComponentOnNewPrefab";
            inst fn FromNewComponentOnRoot() -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromNewComponentOn_Func_2_1(gameObjectGetter: __il::Gc<crate::System::Func_2<__il::Gc<crate::Zenject::InjectContext>, __il::Gc<crate::UnityEngine::GameObject>>>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromNewComponentOn";
            inst fn FromNewComponentOn_GameObject0(gameObject: __il::Gc<crate::UnityEngine::GameObject>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromNewComponentOn";
            inst fn FromNewComponentSibling() -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromNewScriptableObject(resource: __il::Gc<crate::UnityEngine::ScriptableObject>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromNewScriptableObjectResource(resourcePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromResolveAll_0() -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromResolveAll";
            inst fn FromResolveAll_Il2CppObject1(subIdentifier: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromResolveAll";
            inst fn FromResolveAll_Il2CppObject_InjectSources2(subIdentifier: __il::Gc<__il::Il2CppObject>, source: crate::Zenject::InjectSources) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromResolveAll";
            inst fn FromResolveGetterBase<TObj, TResult>(identifier: __il::Gc<__il::Il2CppObject>, method: __il::Gc<crate::System::Func_2<TObj, TResult>>, source: crate::Zenject::InjectSources, matchMultiple: bool) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromResolveInternal(subIdentifier: __il::Gc<__il::Il2CppObject>, matchAll: bool, source: crate::Zenject::InjectSources) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromResolve_0() -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromResolve";
            inst fn FromResolve_Il2CppObject1(subIdentifier: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromResolve";
            inst fn FromResolve_Il2CppObject_InjectSources2(subIdentifier: __il::Gc<__il::Il2CppObject>, source: crate::Zenject::InjectSources) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder> = "FromResolve";
            inst fn FromResource(resourcePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromResources(resourcePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromScriptableObject(resource: __il::Gc<crate::UnityEngine::ScriptableObject>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromScriptableObjectInternal(resource: __il::Gc<crate::UnityEngine::ScriptableObject>, createNew: bool) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromScriptableObjectResource(resourcePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromScriptableObjectResourceInternal(resourcePath: __il::Gc<__il::Il2CppString>, createNew: bool) -> __il::Gc<crate::Zenject::ScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn FromSubContainerResolveAll_0() -> __il::Gc<crate::Zenject::SubContainerBinder> = "FromSubContainerResolveAll";
            inst fn FromSubContainerResolveAll_Il2CppObject1(subIdentifier: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Zenject::SubContainerBinder> = "FromSubContainerResolveAll";
            inst fn FromSubContainerResolveInternal(subIdentifier: __il::Gc<__il::Il2CppObject>, resolveAll: bool) -> __il::Gc<crate::Zenject::SubContainerBinder>;
            inst fn FromSubContainerResolve_0() -> __il::Gc<crate::Zenject::SubContainerBinder> = "FromSubContainerResolve";
            inst fn FromSubContainerResolve_Il2CppObject1(subIdentifier: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Zenject::SubContainerBinder> = "FromSubContainerResolve";
            ctor fn New(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, bindStatement: __il::Gc<crate::Zenject::BindStatement>);
            inst fn _FromNewComponentSibling_b__37_0(container: __il::Gc<crate::Zenject::DiContainer>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Zenject::IProvider> = "<FromNewComponentSibling>b__37_0";
            inst fn _ctor(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, bindStatement: __il::Gc<crate::Zenject::BindStatement>) = ".ctor";
            inst fn get_AllParentTypes() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>;
            inst fn get_BindContainer() -> __il::Gc<crate::Zenject::DiContainer>;
            inst fn get_BindStatement() -> __il::Gc<crate::Zenject::BindStatement>;
            inst fn get_ConcreteTypes() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>;
            inst fn set_BindContainer(value: __il::Gc<crate::Zenject::DiContainer>);
            inst fn set_BindStatement(value: __il::Gc<crate::Zenject::BindStatement>);
            inst fn set_SubFinalizer(value: __il::Gc<crate::Zenject::IBindingFinalizer>);
        }
    }
}

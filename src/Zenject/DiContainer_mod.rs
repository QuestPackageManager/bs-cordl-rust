use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+DiContainer")]
cordl_type! {
    #[il2cpp("Zenject", "DiContainer", feature = "Zenject+DiContainer")]
    class DiContainer: __il::Il2CppObject {
        implements {
            crate::Zenject::IInstantiator,
        }
        fields {
            pub _decorators: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Type>, __il::Gc<crate::Zenject::Internal::IDecoratorProvider>>>,
            pub _providers: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::Zenject::BindingId, __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::DiContainer_ProviderInfo>>>>>,
            pub _containerLookups: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<__il::Gc<crate::Zenject::DiContainer>>>>>,
            pub _resolvesInProgress: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::Zenject::Internal::LookupId>>>,
            pub _resolvesTwiceInProgress: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::Zenject::Internal::LookupId>>>,
            pub _lazyInjector: __il::Gc<crate::Zenject::LazyInstanceInjector>,
            pub _singletonMarkRegistry: __il::Gc<crate::Zenject::Internal::SingletonMarkRegistry>,
            pub _currentBindings: __il::Gc<crate::System::Collections::Generic::Queue_1<__il::Gc<crate::Zenject::BindStatement>>>,
            pub _childBindings: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::BindStatement>>>,
            pub _validatedTypes: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::System::Type>>>,
            pub _validationQueue: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::IValidatable>>>,
            pub _contextTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _hasLookedUpContextTransform: bool,
            pub _inheritedDefaultParent: __il::Gc<crate::UnityEngine::Transform>,
            pub _explicitDefaultParent: __il::Gc<crate::UnityEngine::Transform>,
            pub _hasExplicitDefaultParent: bool,
            pub _settings: __il::Gc<crate::Zenject::ZenjectSettings>,
            pub _hasResolvedRoots: bool,
            pub _isFinalizingBinding: bool,
            pub _isValidating: bool,
            pub _isInstalling: bool,
            pub _AssertOnNewGameObjects_k__BackingField: bool,
        }
        types {
            #[cfg(feature = "Zenject+DiContainer+ProviderInfo")]
            pub ProviderInfo = crate::Zenject::DiContainer_ProviderInfo;
        }
        methods {
            inst fn BindDisposableExecutionOrder_Type_i32_1(_cordl_type: __il::Gc<crate::System::Type>, order: i32) -> __il::Gc<crate::Zenject::CopyNonLazyBinder> = "BindDisposableExecutionOrder";
            inst fn BindDisposableExecutionOrder_i32_0<T>(order: i32) -> __il::Gc<crate::Zenject::CopyNonLazyBinder> = "BindDisposableExecutionOrder";
            inst fn BindExecutionOrder_Type_i32_1(_cordl_type: __il::Gc<crate::System::Type>, order: i32) = "BindExecutionOrder";
            inst fn BindExecutionOrder_i32_0<T>(order: i32) = "BindExecutionOrder";
            inst fn BindFactoryCustomInterface_0<TContract, TFactoryConcrete, TFactoryContract>() -> __il::Gc<crate::Zenject::FactoryToChoiceIdBinder_1<TContract>> = "BindFactoryCustomInterface";
            inst fn BindFactoryCustomInterface_1<TParam1, TContract, TFactoryConcrete, TFactoryContract>() -> __il::Gc<crate::Zenject::FactoryToChoiceIdBinder_2<TParam1, TContract>> = "BindFactoryCustomInterface";
            inst fn BindFactoryCustomInterface_2<TParam1, TParam2, TContract, TFactoryConcrete, TFactoryContract>() -> __il::Gc<crate::Zenject::FactoryToChoiceIdBinder_3<TParam1, TParam2, TContract>> = "BindFactoryCustomInterface";
            inst fn BindFactoryCustomInterface_3<TParam1, TParam2, TParam3, TContract, TFactoryConcrete, TFactoryContract>() -> __il::Gc<crate::Zenject::FactoryToChoiceIdBinder_4<TParam1, TParam2, TParam3, TContract>> = "BindFactoryCustomInterface";
            inst fn BindFactoryCustomInterface_4<TParam1, TParam2, TParam3, TParam4, TContract, TFactoryConcrete, TFactoryContract>() -> __il::Gc<crate::Zenject::FactoryToChoiceIdBinder_5<TParam1, TParam2, TParam3, TParam4, TContract>> = "BindFactoryCustomInterface";
            inst fn BindFactoryCustomInterface_5<TParam1, TParam2, TParam3, TParam4, TParam5, TContract, TFactoryConcrete, TFactoryContract>() -> __il::Gc<crate::Zenject::FactoryToChoiceIdBinder_6<TParam1, TParam2, TParam3, TParam4, TParam5, TContract>> = "BindFactoryCustomInterface";
            inst fn BindFactoryCustomInterface_6<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TContract, TFactoryConcrete, TFactoryContract>() -> __il::Gc<crate::Zenject::FactoryToChoiceIdBinder_7<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TContract>> = "BindFactoryCustomInterface";
            inst fn BindFactoryCustomInterface_7<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TParam7, TParam8, TParam9, TParam10, TContract, TFactoryConcrete, TFactoryContract>() -> __il::Gc<crate::Zenject::FactoryToChoiceIdBinder_11<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TParam7, TParam8, TParam9, TParam10, TContract>> = "BindFactoryCustomInterface";
            inst fn BindFactoryInternal_0<TContract, TFactoryContract, TFactoryConcrete>() -> __il::Gc<crate::Zenject::FactoryToChoiceIdBinder_1<TContract>> = "BindFactoryInternal";
            inst fn BindFactoryInternal_1<TParam1, TContract, TFactoryContract, TFactoryConcrete>() -> __il::Gc<crate::Zenject::FactoryToChoiceIdBinder_2<TParam1, TContract>> = "BindFactoryInternal";
            inst fn BindFactoryInternal_2<TParam1, TParam2, TContract, TFactoryContract, TFactoryConcrete>() -> __il::Gc<crate::Zenject::FactoryToChoiceIdBinder_3<TParam1, TParam2, TContract>> = "BindFactoryInternal";
            inst fn BindFactoryInternal_3<TParam1, TParam2, TParam3, TContract, TFactoryContract, TFactoryConcrete>() -> __il::Gc<crate::Zenject::FactoryToChoiceIdBinder_4<TParam1, TParam2, TParam3, TContract>> = "BindFactoryInternal";
            inst fn BindFactoryInternal_4<TParam1, TParam2, TParam3, TParam4, TContract, TFactoryContract, TFactoryConcrete>() -> __il::Gc<crate::Zenject::FactoryToChoiceIdBinder_5<TParam1, TParam2, TParam3, TParam4, TContract>> = "BindFactoryInternal";
            inst fn BindFactoryInternal_5<TParam1, TParam2, TParam3, TParam4, TParam5, TContract, TFactoryContract, TFactoryConcrete>() -> __il::Gc<crate::Zenject::FactoryToChoiceIdBinder_6<TParam1, TParam2, TParam3, TParam4, TParam5, TContract>> = "BindFactoryInternal";
            inst fn BindFactoryInternal_6<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TContract, TFactoryContract, TFactoryConcrete>() -> __il::Gc<crate::Zenject::FactoryToChoiceIdBinder_7<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TContract>> = "BindFactoryInternal";
            inst fn BindFactoryInternal_7<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TParam7, TParam8, TParam9, TParam10, TContract, TFactoryContract, TFactoryConcrete>() -> __il::Gc<crate::Zenject::FactoryToChoiceIdBinder_11<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TParam7, TParam8, TParam9, TParam10, TContract>> = "BindFactoryInternal";
            inst fn BindFactory_0<TContract, TFactory>() -> __il::Gc<crate::Zenject::FactoryToChoiceIdBinder_1<TContract>> = "BindFactory";
            inst fn BindFactory_1<TParam1, TContract, TFactory>() -> __il::Gc<crate::Zenject::FactoryToChoiceIdBinder_2<TParam1, TContract>> = "BindFactory";
            inst fn BindFactory_2<TParam1, TParam2, TContract, TFactory>() -> __il::Gc<crate::Zenject::FactoryToChoiceIdBinder_3<TParam1, TParam2, TContract>> = "BindFactory";
            inst fn BindFactory_3<TParam1, TParam2, TParam3, TContract, TFactory>() -> __il::Gc<crate::Zenject::FactoryToChoiceIdBinder_4<TParam1, TParam2, TParam3, TContract>> = "BindFactory";
            inst fn BindFactory_4<TParam1, TParam2, TParam3, TParam4, TContract, TFactory>() -> __il::Gc<crate::Zenject::FactoryToChoiceIdBinder_5<TParam1, TParam2, TParam3, TParam4, TContract>> = "BindFactory";
            inst fn BindFactory_5<TParam1, TParam2, TParam3, TParam4, TParam5, TContract, TFactory>() -> __il::Gc<crate::Zenject::FactoryToChoiceIdBinder_6<TParam1, TParam2, TParam3, TParam4, TParam5, TContract>> = "BindFactory";
            inst fn BindFactory_6<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TContract, TFactory>() -> __il::Gc<crate::Zenject::FactoryToChoiceIdBinder_7<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TContract>> = "BindFactory";
            inst fn BindFactory_7<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TParam7, TParam8, TParam9, TParam10, TContract, TFactory>() -> __il::Gc<crate::Zenject::FactoryToChoiceIdBinder_11<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TParam7, TParam8, TParam9, TParam10, TContract>> = "BindFactory";
            inst fn BindFixedTickableExecutionOrder_Type_i32_1(_cordl_type: __il::Gc<crate::System::Type>, order: i32) -> __il::Gc<crate::Zenject::CopyNonLazyBinder> = "BindFixedTickableExecutionOrder";
            inst fn BindFixedTickableExecutionOrder_i32_0<T>(order: i32) -> __il::Gc<crate::Zenject::CopyNonLazyBinder> = "BindFixedTickableExecutionOrder";
            inst fn BindIFactory_0<TContract>() -> __il::Gc<crate::Zenject::FactoryToChoiceIdBinder_1<TContract>> = "BindIFactory";
            inst fn BindIFactory_1<TParam1, TContract>() -> __il::Gc<crate::Zenject::FactoryToChoiceIdBinder_2<TParam1, TContract>> = "BindIFactory";
            inst fn BindIFactory_2<TParam1, TParam2, TContract>() -> __il::Gc<crate::Zenject::FactoryToChoiceIdBinder_3<TParam1, TParam2, TContract>> = "BindIFactory";
            inst fn BindIFactory_3<TParam1, TParam2, TParam3, TContract>() -> __il::Gc<crate::Zenject::FactoryToChoiceIdBinder_4<TParam1, TParam2, TParam3, TContract>> = "BindIFactory";
            inst fn BindIFactory_4<TParam1, TParam2, TParam3, TParam4, TContract>() -> __il::Gc<crate::Zenject::FactoryToChoiceIdBinder_5<TParam1, TParam2, TParam3, TParam4, TContract>> = "BindIFactory";
            inst fn BindIFactory_5<TParam1, TParam2, TParam3, TParam4, TParam5, TContract>() -> __il::Gc<crate::Zenject::FactoryToChoiceIdBinder_6<TParam1, TParam2, TParam3, TParam4, TParam5, TContract>> = "BindIFactory";
            inst fn BindIFactory_6<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TContract>() -> __il::Gc<crate::Zenject::FactoryToChoiceIdBinder_7<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TContract>> = "BindIFactory";
            inst fn BindIFactory_7<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TParam7, TParam8, TParam9, TParam10, TContract>() -> __il::Gc<crate::Zenject::FactoryToChoiceIdBinder_11<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TParam7, TParam8, TParam9, TParam10, TContract>> = "BindIFactory";
            inst fn BindInitializableExecutionOrder_Type_i32_1(_cordl_type: __il::Gc<crate::System::Type>, order: i32) -> __il::Gc<crate::Zenject::CopyNonLazyBinder> = "BindInitializableExecutionOrder";
            inst fn BindInitializableExecutionOrder_i32_0<T>(order: i32) -> __il::Gc<crate::Zenject::CopyNonLazyBinder> = "BindInitializableExecutionOrder";
            inst fn BindInstance<TContract>(instance: TContract) -> __il::Gc<crate::Zenject::IdScopeConcreteIdArgConditionCopyNonLazyBinder>;
            inst fn BindInstances(instances: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            inst fn BindInterfacesAndSelfTo_0<T>() -> __il::Gc<crate::Zenject::FromBinderNonGeneric> = "BindInterfacesAndSelfTo";
            inst fn BindInterfacesAndSelfTo_Type1(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Zenject::FromBinderNonGeneric> = "BindInterfacesAndSelfTo";
            inst fn BindInterfacesTo_0<T>() -> __il::Gc<crate::Zenject::FromBinderNonGeneric> = "BindInterfacesTo";
            inst fn BindInterfacesTo_Type1(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Zenject::FromBinderNonGeneric> = "BindInterfacesTo";
            inst fn BindInternal(bindInfo: __il::Gc<crate::Zenject::BindInfo>, bindingFinalizer: __il::Gc<crate::Zenject::BindStatement>) -> __il::Gc<crate::Zenject::ConcreteIdBinderNonGeneric>;
            inst fn BindLateDisposableExecutionOrder_Type_i32_1(_cordl_type: __il::Gc<crate::System::Type>, order: i32) -> __il::Gc<crate::Zenject::CopyNonLazyBinder> = "BindLateDisposableExecutionOrder";
            inst fn BindLateDisposableExecutionOrder_i32_0<T>(order: i32) -> __il::Gc<crate::Zenject::CopyNonLazyBinder> = "BindLateDisposableExecutionOrder";
            inst fn BindLateTickableExecutionOrder_Type_i32_1(_cordl_type: __il::Gc<crate::System::Type>, order: i32) -> __il::Gc<crate::Zenject::CopyNonLazyBinder> = "BindLateTickableExecutionOrder";
            inst fn BindLateTickableExecutionOrder_i32_0<T>(order: i32) -> __il::Gc<crate::Zenject::CopyNonLazyBinder> = "BindLateTickableExecutionOrder";
            inst fn BindMemoryPoolCustomInterface<TItemContract, TPoolConcrete, TPoolContract>(includeConcreteType: bool) -> __il::Gc<crate::Zenject::MemoryPoolIdInitialSizeMaxSizeBinder_1<TItemContract>>;
            inst fn BindMemoryPoolCustomInterfaceInternal<TItemContract, TPoolConcrete, TPoolContract>(includeConcreteType: bool, statement: __il::Gc<crate::Zenject::BindStatement>) -> __il::Gc<crate::Zenject::MemoryPoolIdInitialSizeMaxSizeBinder_1<TItemContract>>;
            inst fn BindMemoryPoolCustomInterfaceNoFlush<TItemContract, TPoolConcrete, TPoolContract>(includeConcreteType: bool) -> __il::Gc<crate::Zenject::MemoryPoolIdInitialSizeMaxSizeBinder_1<TItemContract>>;
            inst fn BindMemoryPool_0<TItemContract>() -> __il::Gc<crate::Zenject::MemoryPoolIdInitialSizeMaxSizeBinder_1<TItemContract>> = "BindMemoryPool";
            inst fn BindMemoryPool_1<TItemContract, TPool>() -> __il::Gc<crate::Zenject::MemoryPoolIdInitialSizeMaxSizeBinder_1<TItemContract>> = "BindMemoryPool";
            inst fn BindNoFlush<TContract>() -> __il::Gc<crate::Zenject::ConcreteIdBinderGeneric_1<TContract>>;
            inst fn BindPoolableExecutionOrder_Type_i32_1(_cordl_type: __il::Gc<crate::System::Type>, order: i32) -> __il::Gc<crate::Zenject::CopyNonLazyBinder> = "BindPoolableExecutionOrder";
            inst fn BindPoolableExecutionOrder_i32_0<T>(order: i32) -> __il::Gc<crate::Zenject::CopyNonLazyBinder> = "BindPoolableExecutionOrder";
            inst fn BindTickableExecutionOrder_Type_i32_1(_cordl_type: __il::Gc<crate::System::Type>, order: i32) -> __il::Gc<crate::Zenject::CopyNonLazyBinder> = "BindTickableExecutionOrder";
            inst fn BindTickableExecutionOrder_i32_0<T>(order: i32) -> __il::Gc<crate::Zenject::CopyNonLazyBinder> = "BindTickableExecutionOrder";
            inst fn Bind_0<TContract>() -> __il::Gc<crate::Zenject::ConcreteIdBinderGeneric_1<TContract>> = "Bind";
            inst fn Bind_Action_1_4(generator: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::ConventionSelectTypesBinder>>>) -> __il::Gc<crate::Zenject::ConcreteIdBinderNonGeneric> = "Bind";
            inst fn Bind_BindStatement1<TContract>(bindStatement: __il::Gc<crate::Zenject::BindStatement>) -> __il::Gc<crate::Zenject::ConcreteIdBinderGeneric_1<TContract>> = "Bind";
            inst fn Bind_IEnumerable_1_3(contractTypes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>) -> __il::Gc<crate::Zenject::ConcreteIdBinderNonGeneric> = "Bind";
            inst fn Bind_Il2CppArray2(contractTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) -> __il::Gc<crate::Zenject::ConcreteIdBinderNonGeneric> = "Bind";
            inst fn CallInjectMethodsTopDown(injectable: __il::Gc<__il::Il2CppObject>, injectableType: __il::Gc<crate::System::Type>, typeInfo: __il::Gc<crate::Zenject::InjectTypeInfo>, extraArgs: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, context: __il::Gc<crate::Zenject::InjectContext>, concreteIdentifier: __il::Gc<__il::Il2CppObject>, isDryRun: bool);
            inst fn CheckForInstallWarning(context: __il::Gc<crate::Zenject::InjectContext>);
            inst fn CreateAndParentPrefab(prefab: __il::Gc<crate::UnityEngine::Object>, gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>, context: __il::Gc<crate::Zenject::InjectContext>, shouldMakeActive: __il::ByRefMut<bool>) -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn CreateAndParentPrefabResource(resourcePath: __il::Gc<__il::Il2CppString>, gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>, context: __il::Gc<crate::Zenject::InjectContext>, shouldMakeActive: __il::ByRefMut<bool>) -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn CreateEmptyGameObject_GameObjectCreationParameters_InjectContext1(gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>, context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::UnityEngine::GameObject> = "CreateEmptyGameObject";
            inst fn CreateEmptyGameObject_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::GameObject> = "CreateEmptyGameObject";
            inst fn CreateLazyBinding(context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<__il::Il2CppObject>;
            inst fn CreateSubContainer_0() -> __il::Gc<crate::Zenject::DiContainer> = "CreateSubContainer";
            inst fn CreateSubContainer__cordl_bool1(isValidating: bool) -> __il::Gc<crate::Zenject::DiContainer> = "CreateSubContainer";
            inst fn CreateTransformGroup(groupName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn Decorate<TContract>() -> __il::Gc<crate::Zenject::DecoratorToChoiceFromBinder_1<TContract>>;
            inst fn FinalizeBinding(binding: __il::Gc<crate::Zenject::BindStatement>);
            inst fn FlattenInheritanceChain() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::DiContainer>>>;
            inst fn FlushBindings();
            inst fn FlushValidationQueue();
            inst fn GetContainerHeirarchyDistance_DiContainer0(container: __il::Gc<crate::Zenject::DiContainer>) -> i32 = "GetContainerHeirarchyDistance";
            inst fn GetContainerHeirarchyDistance_i32_1(container: __il::Gc<crate::Zenject::DiContainer>, depth: i32) -> crate::System::Nullable_1<i32> = "GetContainerHeirarchyDistance";
            inst fn GetDecoratedInstances(provider: __il::Gc<crate::Zenject::IProvider>, context: __il::Gc<crate::Zenject::InjectContext>, buffer: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>);
            inst fn GetDependencyContracts_0<TContract>() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>> = "GetDependencyContracts";
            inst fn GetDependencyContracts_Type1(contract: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>> = "GetDependencyContracts";
            inst fn GetLocalProviders(bindingId: crate::Zenject::BindingId, buffer: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::DiContainer_ProviderInfo>>>);
            inst fn GetPrefabAsGameObject(prefab: __il::Gc<crate::UnityEngine::Object>) -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn GetProviderMatches(context: __il::Gc<crate::Zenject::InjectContext>, buffer: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::DiContainer_ProviderInfo>>>);
            inst fn GetProvidersForContract(bindingId: crate::Zenject::BindingId, sourceType: crate::Zenject::InjectSources, buffer: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::DiContainer_ProviderInfo>>>);
            inst fn GetTransformGroup(gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>, context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn HasBindingId_Il2CppObject0<TContract>(identifier: __il::Gc<__il::Il2CppObject>) -> bool = "HasBindingId";
            inst fn HasBindingId_Type_Il2CppObject1(contractType: __il::Gc<crate::System::Type>, identifier: __il::Gc<__il::Il2CppObject>) -> bool = "HasBindingId";
            inst fn HasBindingId_Type_Il2CppObject_InjectSources2(contractType: __il::Gc<crate::System::Type>, identifier: __il::Gc<__il::Il2CppObject>, sourceType: crate::Zenject::InjectSources) -> bool = "HasBindingId";
            inst fn HasBinding_0<TContract>() -> bool = "HasBinding";
            inst fn HasBinding_InjectContext2(context: __il::Gc<crate::Zenject::InjectContext>) -> bool = "HasBinding";
            inst fn HasBinding_Type1(contractType: __il::Gc<crate::System::Type>) -> bool = "HasBinding";
            inst fn InjectExplicitInternal(injectable: __il::Gc<__il::Il2CppObject>, injectableType: __il::Gc<crate::System::Type>, extraArgs: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, context: __il::Gc<crate::Zenject::InjectContext>, concreteIdentifier: __il::Gc<__il::Il2CppObject>);
            inst fn InjectExplicit_List_1_0(injectable: __il::Gc<__il::Il2CppObject>, extraArgs: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>) = "InjectExplicit";
            inst fn InjectExplicit_Type_List_1_InjectContext_Il2CppObject1(injectable: __il::Gc<__il::Il2CppObject>, injectableType: __il::Gc<crate::System::Type>, extraArgs: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, context: __il::Gc<crate::Zenject::InjectContext>, concreteIdentifier: __il::Gc<__il::Il2CppObject>) = "InjectExplicit";
            inst fn InjectGameObject(gameObject: __il::Gc<crate::UnityEngine::GameObject>);
            inst fn InjectGameObjectForComponentExplicit(gameObject: __il::Gc<crate::UnityEngine::GameObject>, componentType: __il::Gc<crate::System::Type>, extraArgs: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, context: __il::Gc<crate::Zenject::InjectContext>, concreteIdentifier: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::UnityEngine::Component>;
            inst fn InjectGameObjectForComponent_GameObject0<T>(gameObject: __il::Gc<crate::UnityEngine::GameObject>) -> T = "InjectGameObjectForComponent";
            inst fn InjectGameObjectForComponent_IEnumerable_1_1<T>(gameObject: __il::Gc<crate::UnityEngine::GameObject>, extraArgs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppObject>>>) -> T = "InjectGameObjectForComponent";
            inst fn InjectGameObjectForComponent_Type_IEnumerable_1_2(gameObject: __il::Gc<crate::UnityEngine::GameObject>, componentType: __il::Gc<crate::System::Type>, extraArgs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject> = "InjectGameObjectForComponent";
            inst fn InjectMembersTopDown(injectable: __il::Gc<__il::Il2CppObject>, injectableType: __il::Gc<crate::System::Type>, typeInfo: __il::Gc<crate::Zenject::InjectTypeInfo>, extraArgs: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, context: __il::Gc<crate::Zenject::InjectContext>, concreteIdentifier: __il::Gc<__il::Il2CppObject>, isDryRun: bool);
            inst fn Inject_IEnumerable_1_1(injectable: __il::Gc<__il::Il2CppObject>, extraArgs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppObject>>>) = "Inject";
            inst fn Inject_Il2CppObject0(injectable: __il::Gc<__il::Il2CppObject>) = "Inject";
            inst fn InstallDefaultBindings();
            inst fn Install_0<TInstaller>() = "Install";
            inst fn Install_Il2CppArray1<TInstaller>(extraArgs: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "Install";
            inst fn InstantiateComponentExplicit(componentType: __il::Gc<crate::System::Type>, gameObject: __il::Gc<crate::UnityEngine::GameObject>, extraArgs: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>) -> __il::Gc<crate::UnityEngine::Component>;
            inst fn InstantiateComponentOnNewGameObject_0<T>() -> T = "InstantiateComponentOnNewGameObject";
            inst fn InstantiateComponentOnNewGameObject_IEnumerable_1_1<T>(extraArgs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppObject>>>) -> T = "InstantiateComponentOnNewGameObject";
            inst fn InstantiateComponentOnNewGameObject_Il2CppString2<T>(gameObjectName: __il::Gc<__il::Il2CppString>) -> T = "InstantiateComponentOnNewGameObject";
            inst fn InstantiateComponentOnNewGameObject_Il2CppString_IEnumerable_1_3<T>(gameObjectName: __il::Gc<__il::Il2CppString>, extraArgs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppObject>>>) -> T = "InstantiateComponentOnNewGameObject";
            inst fn InstantiateComponent_GameObject0<TContract>(gameObject: __il::Gc<crate::UnityEngine::GameObject>) -> TContract = "InstantiateComponent";
            inst fn InstantiateComponent_GameObject_IEnumerable_1_1<TContract>(gameObject: __il::Gc<crate::UnityEngine::GameObject>, extraArgs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppObject>>>) -> TContract = "InstantiateComponent";
            inst fn InstantiateComponent_Type_GameObject2(componentType: __il::Gc<crate::System::Type>, gameObject: __il::Gc<crate::UnityEngine::GameObject>) -> __il::Gc<crate::UnityEngine::Component> = "InstantiateComponent";
            inst fn InstantiateComponent_Type_GameObject_IEnumerable_1_3(componentType: __il::Gc<crate::System::Type>, gameObject: __il::Gc<crate::UnityEngine::GameObject>, extraArgs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<crate::UnityEngine::Component> = "InstantiateComponent";
            inst fn InstantiateExplicit_List_1_0<T>(extraArgs: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>) -> T = "InstantiateExplicit";
            inst fn InstantiateExplicit_Type_List_1_1(concreteType: __il::Gc<crate::System::Type>, extraArgs: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>) -> __il::Gc<__il::Il2CppObject> = "InstantiateExplicit";
            inst fn InstantiateExplicit_Type__cordl_bool_List_1_InjectContext_Il2CppObject2(concreteType: __il::Gc<crate::System::Type>, autoInject: bool, extraArgs: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, context: __il::Gc<crate::Zenject::InjectContext>, concreteIdentifier: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject> = "InstantiateExplicit";
            inst fn InstantiateInternal(concreteType: __il::Gc<crate::System::Type>, autoInject: bool, extraArgs: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, context: __il::Gc<crate::Zenject::InjectContext>, concreteIdentifier: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            inst fn InstantiateLazy_0<T>() -> __il::Gc<crate::System::Lazy_1<T>> = "InstantiateLazy";
            inst fn InstantiateLazy_Type1<T>(concreteType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Lazy_1<T>> = "InstantiateLazy";
            inst fn InstantiatePrefabForComponentExplicit_GameObjectCreationParameters1(componentType: __il::Gc<crate::System::Type>, prefab: __il::Gc<crate::UnityEngine::Object>, extraArgs: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>) -> __il::Gc<__il::Il2CppObject> = "InstantiatePrefabForComponentExplicit";
            inst fn InstantiatePrefabForComponentExplicit_InjectContext_Il2CppObject_GameObjectCreationParameters2(componentType: __il::Gc<crate::System::Type>, prefab: __il::Gc<crate::UnityEngine::Object>, extraArgs: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, context: __il::Gc<crate::Zenject::InjectContext>, concreteIdentifier: __il::Gc<__il::Il2CppObject>, gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>) -> __il::Gc<__il::Il2CppObject> = "InstantiatePrefabForComponentExplicit";
            inst fn InstantiatePrefabForComponentExplicit_Type_Object_List_1_0(componentType: __il::Gc<crate::System::Type>, prefab: __il::Gc<crate::UnityEngine::Object>, extraArgs: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>) -> __il::Gc<__il::Il2CppObject> = "InstantiatePrefabForComponentExplicit";
            inst fn InstantiatePrefabForComponent_Object0<T>(prefab: __il::Gc<crate::UnityEngine::Object>) -> T = "InstantiatePrefabForComponent";
            inst fn InstantiatePrefabForComponent_Object_IEnumerable_1_1<T>(prefab: __il::Gc<crate::UnityEngine::Object>, extraArgs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppObject>>>) -> T = "InstantiatePrefabForComponent";
            inst fn InstantiatePrefabForComponent_Object_Transform2<T>(prefab: __il::Gc<crate::UnityEngine::Object>, parentTransform: __il::Gc<crate::UnityEngine::Transform>) -> T = "InstantiatePrefabForComponent";
            inst fn InstantiatePrefabForComponent_Object_Transform_IEnumerable_1_3<T>(prefab: __il::Gc<crate::UnityEngine::Object>, parentTransform: __il::Gc<crate::UnityEngine::Transform>, extraArgs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppObject>>>) -> T = "InstantiatePrefabForComponent";
            inst fn InstantiatePrefabForComponent_Object_Vector3_Quaternion_Transform4<T>(prefab: __il::Gc<crate::UnityEngine::Object>, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, parentTransform: __il::Gc<crate::UnityEngine::Transform>) -> T = "InstantiatePrefabForComponent";
            inst fn InstantiatePrefabForComponent_Object_Vector3_Quaternion_Transform_IEnumerable_1_5<T>(prefab: __il::Gc<crate::UnityEngine::Object>, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, parentTransform: __il::Gc<crate::UnityEngine::Transform>, extraArgs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppObject>>>) -> T = "InstantiatePrefabForComponent";
            inst fn InstantiatePrefabForComponent_Type_Object_IEnumerable_1_GameObjectCreationParameters7(concreteType: __il::Gc<crate::System::Type>, prefab: __il::Gc<crate::UnityEngine::Object>, extraArgs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppObject>>>, creationInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>) -> __il::Gc<__il::Il2CppObject> = "InstantiatePrefabForComponent";
            inst fn InstantiatePrefabForComponent_Type_Object_Transform_IEnumerable_1_6(concreteType: __il::Gc<crate::System::Type>, prefab: __il::Gc<crate::UnityEngine::Object>, parentTransform: __il::Gc<crate::UnityEngine::Transform>, extraArgs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject> = "InstantiatePrefabForComponent";
            inst fn InstantiatePrefabResourceForComponentExplicit_GameObjectCreationParameters0(componentType: __il::Gc<crate::System::Type>, resourcePath: __il::Gc<__il::Il2CppString>, extraArgs: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, creationInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>) -> __il::Gc<__il::Il2CppObject> = "InstantiatePrefabResourceForComponentExplicit";
            inst fn InstantiatePrefabResourceForComponentExplicit_InjectContext_Il2CppObject_GameObjectCreationParameters1(componentType: __il::Gc<crate::System::Type>, resourcePath: __il::Gc<__il::Il2CppString>, extraArgs: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, context: __il::Gc<crate::Zenject::InjectContext>, concreteIdentifier: __il::Gc<__il::Il2CppObject>, creationInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>) -> __il::Gc<__il::Il2CppObject> = "InstantiatePrefabResourceForComponentExplicit";
            inst fn InstantiatePrefabResourceForComponent_Il2CppString0<T>(resourcePath: __il::Gc<__il::Il2CppString>) -> T = "InstantiatePrefabResourceForComponent";
            inst fn InstantiatePrefabResourceForComponent_Il2CppString_IEnumerable_1_1<T>(resourcePath: __il::Gc<__il::Il2CppString>, extraArgs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppObject>>>) -> T = "InstantiatePrefabResourceForComponent";
            inst fn InstantiatePrefabResourceForComponent_Il2CppString_Transform2<T>(resourcePath: __il::Gc<__il::Il2CppString>, parentTransform: __il::Gc<crate::UnityEngine::Transform>) -> T = "InstantiatePrefabResourceForComponent";
            inst fn InstantiatePrefabResourceForComponent_Il2CppString_Transform_IEnumerable_1_3<T>(resourcePath: __il::Gc<__il::Il2CppString>, parentTransform: __il::Gc<crate::UnityEngine::Transform>, extraArgs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppObject>>>) -> T = "InstantiatePrefabResourceForComponent";
            inst fn InstantiatePrefabResourceForComponent_Il2CppString_Vector3_Quaternion_Transform4<T>(resourcePath: __il::Gc<__il::Il2CppString>, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, parentTransform: __il::Gc<crate::UnityEngine::Transform>) -> T = "InstantiatePrefabResourceForComponent";
            inst fn InstantiatePrefabResourceForComponent_Il2CppString_Vector3_Quaternion_Transform_IEnumerable_1_5<T>(resourcePath: __il::Gc<__il::Il2CppString>, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, parentTransform: __il::Gc<crate::UnityEngine::Transform>, extraArgs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppObject>>>) -> T = "InstantiatePrefabResourceForComponent";
            inst fn InstantiatePrefabResourceForComponent_Type_Il2CppString_Transform_IEnumerable_1_6(concreteType: __il::Gc<crate::System::Type>, resourcePath: __il::Gc<__il::Il2CppString>, parentTransform: __il::Gc<crate::UnityEngine::Transform>, extraArgs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject> = "InstantiatePrefabResourceForComponent";
            inst fn InstantiatePrefabResource_GameObjectCreationParameters3(resourcePath: __il::Gc<__il::Il2CppString>, creationInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>) -> __il::Gc<crate::UnityEngine::GameObject> = "InstantiatePrefabResource";
            inst fn InstantiatePrefabResource_Il2CppString0(resourcePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::GameObject> = "InstantiatePrefabResource";
            inst fn InstantiatePrefabResource_Transform1(resourcePath: __il::Gc<__il::Il2CppString>, parentTransform: __il::Gc<crate::UnityEngine::Transform>) -> __il::Gc<crate::UnityEngine::GameObject> = "InstantiatePrefabResource";
            inst fn InstantiatePrefabResource_Vector3_Quaternion_Transform2(resourcePath: __il::Gc<__il::Il2CppString>, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, parentTransform: __il::Gc<crate::UnityEngine::Transform>) -> __il::Gc<crate::UnityEngine::GameObject> = "InstantiatePrefabResource";
            inst fn InstantiatePrefab_GameObjectCreationParameters3(prefab: __il::Gc<crate::UnityEngine::Object>, gameObjectBindInfo: __il::Gc<crate::Zenject::GameObjectCreationParameters>) -> __il::Gc<crate::UnityEngine::GameObject> = "InstantiatePrefab";
            inst fn InstantiatePrefab_Object0(prefab: __il::Gc<crate::UnityEngine::Object>) -> __il::Gc<crate::UnityEngine::GameObject> = "InstantiatePrefab";
            inst fn InstantiatePrefab_Transform1(prefab: __il::Gc<crate::UnityEngine::Object>, parentTransform: __il::Gc<crate::UnityEngine::Transform>) -> __il::Gc<crate::UnityEngine::GameObject> = "InstantiatePrefab";
            inst fn InstantiatePrefab_Vector3_Quaternion_Transform2(prefab: __il::Gc<crate::UnityEngine::Object>, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, parentTransform: __il::Gc<crate::UnityEngine::Transform>) -> __il::Gc<crate::UnityEngine::GameObject> = "InstantiatePrefab";
            inst fn InstantiateScriptableObjectResourceExplicit(scriptableObjectType: __il::Gc<crate::System::Type>, resourcePath: __il::Gc<__il::Il2CppString>, extraArgs: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>) -> __il::Gc<__il::Il2CppObject>;
            inst fn InstantiateScriptableObjectResource_Il2CppString0<T>(resourcePath: __il::Gc<__il::Il2CppString>) -> T = "InstantiateScriptableObjectResource";
            inst fn InstantiateScriptableObjectResource_Il2CppString_IEnumerable_1_1<T>(resourcePath: __il::Gc<__il::Il2CppString>, extraArgs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppObject>>>) -> T = "InstantiateScriptableObjectResource";
            inst fn InstantiateScriptableObjectResource_Type_Il2CppString2(scriptableObjectType: __il::Gc<crate::System::Type>, resourcePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject> = "InstantiateScriptableObjectResource";
            inst fn InstantiateScriptableObjectResource_Type_Il2CppString_IEnumerable_1_3(scriptableObjectType: __il::Gc<crate::System::Type>, resourcePath: __il::Gc<__il::Il2CppString>, extraArgs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject> = "InstantiateScriptableObjectResource";
            inst fn Instantiate_0<T>() -> T = "Instantiate";
            inst fn Instantiate_IEnumerable_1_1<T>(extraArgs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppObject>>>) -> T = "Instantiate";
            inst fn Instantiate_Type2(concreteType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "Instantiate";
            inst fn Instantiate_Type_IEnumerable_1_3(concreteType: __il::Gc<crate::System::Type>, extraArgs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject> = "Instantiate";
            inst fn LazyInject<T>(instance: T) -> T;
            ctor fn New_2();
            ctor fn New_DiContainer4(parentContainer: __il::Gc<crate::Zenject::DiContainer>);
            ctor fn New_DiContainer__cordl_bool3(parentContainer: __il::Gc<crate::Zenject::DiContainer>, isValidating: bool);
            ctor fn New_IEnumerable_1_5(parentContainers: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Zenject::DiContainer>>>);
            ctor fn New_IEnumerable_1__cordl_bool0(parentContainersEnumerable: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Zenject::DiContainer>>>, isValidating: bool);
            ctor fn New__cordl_bool1(isValidating: bool);
            inst fn QueueForInject(instance: __il::Gc<__il::Il2CppObject>);
            inst fn QueueForValidate(validatable: __il::Gc<crate::Zenject::IValidatable>);
            inst fn RebindId_Il2CppObject0<TContract>(identifier: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Zenject::ConcreteBinderGeneric_1<TContract>> = "RebindId";
            inst fn RebindId_Type_Il2CppObject1(contractType: __il::Gc<crate::System::Type>, identifier: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Zenject::ConcreteBinderNonGeneric> = "RebindId";
            inst fn Rebind_0<TContract>() -> __il::Gc<crate::Zenject::ConcreteBinderGeneric_1<TContract>> = "Rebind";
            inst fn Rebind_Type1(contractType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Zenject::ConcreteBinderNonGeneric> = "Rebind";
            inst fn RegisterProvider(bindingId: crate::Zenject::BindingId, condition: __il::Gc<crate::Zenject::BindingCondition>, provider: __il::Gc<crate::Zenject::IProvider>, nonLazy: bool);
            inst fn ResolveAll_2<TContract>() -> __il::Gc<crate::System::Collections::Generic::List_1<TContract>> = "ResolveAll";
            inst fn ResolveAll_InjectContext0(context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::System::Collections::IList> = "ResolveAll";
            inst fn ResolveAll_InjectContext_List_1_1(context: __il::Gc<crate::Zenject::InjectContext>, buffer: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>) = "ResolveAll";
            inst fn ResolveAll_Type3(contractType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Collections::IList> = "ResolveAll";
            inst fn ResolveDependencyRoots();
            inst fn ResolveIdAll_Il2CppObject0<TContract>(identifier: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Collections::Generic::List_1<TContract>> = "ResolveIdAll";
            inst fn ResolveIdAll_Type_Il2CppObject1(contractType: __il::Gc<crate::System::Type>, identifier: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Collections::IList> = "ResolveIdAll";
            inst fn ResolveId_Il2CppObject0<TContract>(identifier: __il::Gc<__il::Il2CppObject>) -> TContract = "ResolveId";
            inst fn ResolveId_Type_Il2CppObject1(contractType: __il::Gc<crate::System::Type>, identifier: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject> = "ResolveId";
            inst fn ResolveLazy_0<T>() -> __il::Gc<crate::System::Lazy_1<T>> = "ResolveLazy";
            inst fn ResolveLazy_Type1<T>(concreteType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Lazy_1<T>> = "ResolveLazy";
            inst fn ResolveRoots();
            inst fn ResolveTypeAll_InjectContext2(context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Type>>> = "ResolveTypeAll";
            inst fn ResolveTypeAll_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Type>>> = "ResolveTypeAll";
            inst fn ResolveTypeAll_Type_Il2CppObject1(_cordl_type: __il::Gc<crate::System::Type>, identifier: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Type>>> = "ResolveTypeAll";
            inst fn ResolveType_0<T>() -> __il::Gc<crate::System::Type> = "ResolveType";
            inst fn ResolveType_InjectContext2(context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::System::Type> = "ResolveType";
            inst fn ResolveType_Type1(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type> = "ResolveType";
            inst fn Resolve_2<TContract>() -> TContract = "Resolve";
            inst fn Resolve_BindingId0(id: crate::Zenject::BindingId) -> __il::Gc<__il::Il2CppObject> = "Resolve";
            inst fn Resolve_InjectContext1(context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<__il::Il2CppObject> = "Resolve";
            inst fn Resolve_Type3(contractType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "Resolve";
            inst fn SafeGetInstances(providerInfo: __il::Gc<crate::Zenject::DiContainer_ProviderInfo>, context: __il::Gc<crate::Zenject::InjectContext>, instances: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>);
            inst fn ShouldInheritBinding(binding: __il::Gc<crate::Zenject::BindStatement>, ancestorContainer: __il::Gc<crate::Zenject::DiContainer>) -> bool;
            inst fn StartBinding(flush: bool) -> __il::Gc<crate::Zenject::BindStatement>;
            inst fn TryGetDecoratorProvider(contractType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Zenject::Internal::IDecoratorProvider>;
            inst fn TryGetUniqueProvider(context: __il::Gc<crate::Zenject::InjectContext>) -> __il::Gc<crate::Zenject::DiContainer_ProviderInfo>;
            inst fn TryResolveId_Il2CppObject0<TContract>(identifier: __il::Gc<__il::Il2CppObject>) -> TContract = "TryResolveId";
            inst fn TryResolveId_Type_Il2CppObject1(contractType: __il::Gc<crate::System::Type>, identifier: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject> = "TryResolveId";
            inst fn TryResolve_0<TContract>() -> TContract = "TryResolve";
            inst fn TryResolve_Type1(contractType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "TryResolve";
            inst fn UnbindAll();
            inst fn UnbindId_Il2CppObject0<TContract>(identifier: __il::Gc<__il::Il2CppObject>) -> bool = "UnbindId";
            inst fn UnbindId_Il2CppObject2<TContract, TConcrete>(identifier: __il::Gc<__il::Il2CppObject>) -> bool = "UnbindId";
            inst fn UnbindId_Type_Il2CppObject1(contractType: __il::Gc<crate::System::Type>, identifier: __il::Gc<__il::Il2CppObject>) -> bool = "UnbindId";
            inst fn UnbindId_Type_Type_Il2CppObject3(contractType: __il::Gc<crate::System::Type>, concreteType: __il::Gc<crate::System::Type>, identifier: __il::Gc<__il::Il2CppObject>) -> bool = "UnbindId";
            inst fn UnbindInterfacesTo_0<TConcrete>() = "UnbindInterfacesTo";
            inst fn UnbindInterfacesTo_Type1(concreteType: __il::Gc<crate::System::Type>) = "UnbindInterfacesTo";
            inst fn Unbind_0<TContract>() -> bool = "Unbind";
            inst fn Unbind_2<TContract, TConcrete>() -> bool = "Unbind";
            inst fn Unbind_Type1(contractType: __il::Gc<crate::System::Type>) -> bool = "Unbind";
            inst fn Unbind_Type_Type3(contractType: __il::Gc<crate::System::Type>, concreteType: __il::Gc<crate::System::Type>) -> bool = "Unbind";
            inst fn ValidateFullResolve();
            inst fn _ctor_2() = ".ctor";
            inst fn _ctor_DiContainer4(parentContainer: __il::Gc<crate::Zenject::DiContainer>) = ".ctor";
            inst fn _ctor_DiContainer__cordl_bool3(parentContainer: __il::Gc<crate::Zenject::DiContainer>, isValidating: bool) = ".ctor";
            inst fn _ctor_IEnumerable_1_5(parentContainers: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Zenject::DiContainer>>>) = ".ctor";
            inst fn _ctor_IEnumerable_1__cordl_bool0(parentContainersEnumerable: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Zenject::DiContainer>>>, isValidating: bool) = ".ctor";
            inst fn _ctor__cordl_bool1(isValidating: bool) = ".ctor";
            inst fn get_AllContracts() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::Zenject::BindingId>>;
            inst fn get_AllProviders() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Zenject::IProvider>>>;
            inst fn get_AncestorContainers() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Zenject::DiContainer>>>;
            inst fn get_AssertOnNewGameObjects() -> bool;
            inst fn get_ChecksForCircularDependencies() -> bool;
            inst fn get_ContextTransform() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_DefaultParent() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_InheritedDefaultParent() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_IsInstalling() -> bool;
            inst fn get_IsValidating() -> bool;
            inst fn get_ParentContainers() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Zenject::DiContainer>>>;
            inst fn get_Settings() -> __il::Gc<crate::Zenject::ZenjectSettings>;
            inst fn get_SingletonMarkRegistry() -> __il::Gc<crate::Zenject::Internal::SingletonMarkRegistry>;
            inst fn set_AssertOnNewGameObjects(value: bool);
            inst fn set_DefaultParent(value: __il::Gc<crate::UnityEngine::Transform>);
            inst fn set_IsInstalling(value: bool);
            inst fn set_Settings(value: __il::Gc<crate::Zenject::ZenjectSettings>);
        }
    }
}
#[cfg(feature = "cordl_class_Zenject+DiContainer+ProviderInfo")]
cordl_type! {
    #[il2cpp("Zenject", "DiContainer/ProviderInfo", feature = "Zenject+DiContainer+ProviderInfo")]
    class DiContainer_ProviderInfo: __il::Il2CppObject {
        fields {
            pub Container: __il::Gc<crate::Zenject::DiContainer>,
            pub NonLazy: bool,
            pub Provider: __il::Gc<crate::Zenject::IProvider>,
            pub Condition: __il::Gc<crate::Zenject::BindingCondition>,
        }
        methods {
            ctor fn New(provider: __il::Gc<crate::Zenject::IProvider>, condition: __il::Gc<crate::Zenject::BindingCondition>, nonLazy: bool, container: __il::Gc<crate::Zenject::DiContainer>);
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor(provider: __il::Gc<crate::Zenject::IProvider>, condition: __il::Gc<crate::Zenject::BindingCondition>, nonLazy: bool, container: __il::Gc<crate::Zenject::DiContainer>) = ".ctor";
        }
    }
}

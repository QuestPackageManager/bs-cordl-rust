use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+ResourceManager")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement", "ResourceManager", feature = "UnityEngine+ResourceManagement+ResourceManager")]
    class ResourceManager: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _InternalIdTransformFunc_k__BackingField: __il::Gc<crate::System::Func_2<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, __il::Gc<__il::Il2CppString>>>,
            pub _WebRequestOverride_k__BackingField: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Networking::UnityWebRequest>>>,
            pub CallbackHooksEnabled: bool,
            pub m_ResourceProviders: __il::Gc<crate::GlobalNamespace::ListWithEvents_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceProviders::IResourceProvider>>>,
            pub m_allocator: __il::Gc<crate::UnityEngine::ResourceManagement::Util::IAllocationStrategy>,
            pub m_UpdateReceivers: __il::Gc<crate::GlobalNamespace::ListWithEvents_1<__il::Gc<crate::UnityEngine::ResourceManagement::IUpdateReceiver>>>,
            pub m_UpdateReceiversToRemove: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ResourceManagement::IUpdateReceiver>>>,
            pub m_UpdatingReceivers: bool,
            pub m_InsideUpdateMethod: bool,
            pub m_providerMap: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::UnityEngine::ResourceManagement::ResourceProviders::IResourceProvider>>>,
            pub m_AssetOperationCache: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::ResourceManagement::Util::IOperationCacheKey>, __il::Gc<crate::UnityEngine::ResourceManagement::AsyncOperations::IAsyncOperation>>>,
            pub m_TrackedInstanceOperations: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager_InstanceOperation>>>,
            pub m_UpdateCallbacks: __il::Gc<crate::GlobalNamespace::DelegateList_1<f32>>,
            pub m_DeferredCompleteCallbacks: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ResourceManagement::AsyncOperations::IAsyncOperation>>>,
            pub m_InsideExecuteDeferredCallbacksMethod: bool,
            pub m_DeferredCallbacksToRegister: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ResourceManagement::ResourceManager_DeferredCallbackRegisterRequest>>,
            pub m_ReleaseOpNonCached: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::ResourceManagement::AsyncOperations::IAsyncOperation>>>,
            pub m_ReleaseOpCached: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::ResourceManagement::AsyncOperations::IAsyncOperation>>>,
            pub m_ReleaseInstanceOp: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::ResourceManagement::AsyncOperations::IAsyncOperation>>>,
            pub _CertificateHandlerInstance_k__BackingField: __il::Gc<crate::UnityEngine::Networking::CertificateHandler>,
            pub m_RegisteredForCallbacks: bool,
            pub m_ProviderOperationTypeCache: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Type>, __il::Gc<crate::System::Type>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+ResourceManagement+ResourceManager+CompletedOperation_1")]
            pub CompletedOperation_1<TObject> = crate::UnityEngine::ResourceManagement::ResourceManager_CompletedOperation_1<TObject>;
            #[cfg(feature = "UnityEngine+ResourceManagement+ResourceManager+DeferredCallbackRegisterRequest")]
            pub DeferredCallbackRegisterRequest = crate::UnityEngine::ResourceManagement::ResourceManager_DeferredCallbackRegisterRequest;
            #[cfg(feature = "UnityEngine+ResourceManagement+ResourceManager+DiagnosticEventType")]
            pub DiagnosticEventType = crate::UnityEngine::ResourceManagement::ResourceManager_DiagnosticEventType;
            #[cfg(feature = "UnityEngine+ResourceManagement+ResourceManager+InstanceOperation")]
            pub InstanceOperation = crate::UnityEngine::ResourceManagement::ResourceManager_InstanceOperation;
        }
        methods {
            inst fn AcquireGroupOpFromCache(key: __il::Gc<crate::UnityEngine::ResourceManagement::Util::IOperationCacheKey>) -> __il::Gc<crate::UnityEngine::ResourceManagement::AsyncOperations::GroupOperation>;
            inst fn Acquire_AsyncOperationHandle1(handle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle) = "Acquire";
            inst fn Acquire_AsyncOperationHandle_1_0<TObject>(handle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObject>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObject> = "Acquire";
            inst fn AddOperationToCache(key: __il::Gc<crate::UnityEngine::ResourceManagement::Util::IOperationCacheKey>, operation: __il::Gc<crate::UnityEngine::ResourceManagement::AsyncOperations::IAsyncOperation>);
            inst fn AddUpdateReceiver(receiver: __il::Gc<crate::UnityEngine::ResourceManagement::IUpdateReceiver>);
            inst fn CachedOperationCount() -> i32;
            inst fn CalculateLocationsHash(locations: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>, t: __il::Gc<crate::System::Type>) -> i32;
            inst fn CleanupSceneInstances(scene: crate::UnityEngine::SceneManagement::Scene);
            inst fn ClearOperationCache();
            inst fn CreateCacheKeyForLocation(provider: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceProviders::IResourceProvider>, location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, desiredType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::UnityEngine::ResourceManagement::Util::IOperationCacheKey>;
            inst fn CreateChainOperation_AsyncOperationHandle1<TObject>(dependentOp: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle, callback: __il::Gc<crate::System::Func_2<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle, crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObject>>>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObject> = "CreateChainOperation";
            inst fn CreateChainOperation_AsyncOperationHandle_1_0<TObject, TObjectDependency>(dependentOp: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObjectDependency>, callback: __il::Gc<crate::System::Func_2<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObjectDependency>, crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObject>>>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObject> = "CreateChainOperation";
            inst fn CreateChainOperation_AsyncOperationHandle_1__cordl_bool2<TObject, TObjectDependency>(dependentOp: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObjectDependency>, callback: __il::Gc<crate::System::Func_2<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObjectDependency>, crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObject>>>, releaseDependenciesOnFailure: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObject> = "CreateChainOperation";
            inst fn CreateChainOperation_AsyncOperationHandle__cordl_bool3<TObject>(dependentOp: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle, callback: __il::Gc<crate::System::Func_2<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle, crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObject>>>, releaseDependenciesOnFailure: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObject> = "CreateChainOperation";
            inst fn CreateCompletedOperation<TObject>(result: TObject, errorMsg: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObject>;
            inst fn CreateCompletedOperationInternal<TObject>(result: TObject, success: bool, exception: __il::Gc<crate::System::Exception>, releaseDependenciesOnFailure: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObject>;
            inst fn CreateCompletedOperationWithException<TObject>(result: TObject, exception: __il::Gc<crate::System::Exception>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObject>;
            inst fn CreateGenericGroupOperation(operations: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>, releasedCachedOpOnComplete: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>>;
            inst fn CreateGroupOperation_IList_1_0<T>(locations: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>> = "CreateGroupOperation";
            inst fn CreateGroupOperation__cordl_bool1<T>(locations: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>, allowFailedDependencies: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>> = "CreateGroupOperation";
            inst fn CreateOperation<T>(actualType: __il::Gc<crate::System::Type>, typeHash: i32, cacheKey: __il::Gc<crate::UnityEngine::ResourceManagement::Util::IOperationCacheKey>, onDestroyAction: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::ResourceManagement::AsyncOperations::IAsyncOperation>>>) -> T;
            inst fn Dispose();
            inst fn ExecuteDeferredCallbacks();
            inst fn GetDefaultTypeForLocation(loc: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>) -> __il::Gc<crate::System::Type>;
            inst fn GetOperationFromCache(location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, desiredType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::UnityEngine::ResourceManagement::AsyncOperations::IAsyncOperation>;
            inst fn GetResourceProvider(t: __il::Gc<crate::System::Type>, location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>) -> __il::Gc<crate::UnityEngine::ResourceManagement::ResourceProviders::IResourceProvider>;
            inst fn IsOperationCached(key: __il::Gc<crate::UnityEngine::ResourceManagement::Util::IOperationCacheKey>) -> bool;
            ctor fn New(alloc: __il::Gc<crate::UnityEngine::ResourceManagement::Util::IAllocationStrategy>);
            inst fn OnInstanceOperationDestroy(o: __il::Gc<crate::UnityEngine::ResourceManagement::AsyncOperations::IAsyncOperation>);
            inst fn OnObjectAdded(obj: __il::Gc<__il::Il2CppObject>);
            inst fn OnObjectRemoved(obj: __il::Gc<__il::Il2CppObject>);
            inst fn OnOperationDestroyCached(o: __il::Gc<crate::UnityEngine::ResourceManagement::AsyncOperations::IAsyncOperation>);
            inst fn OnOperationDestroyNonCached(o: __il::Gc<crate::UnityEngine::ResourceManagement::AsyncOperations::IAsyncOperation>);
            inst fn ProvideInstance(provider: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceProviders::IInstanceProvider>, location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, instantiateParameters: crate::UnityEngine::ResourceManagement::ResourceProviders::InstantiationParameters) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::UnityEngine::GameObject>>;
            inst fn ProvideResourceGroupCached(locations: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>, groupHash: i32, desiredType: __il::Gc<crate::System::Type>, callback: __il::Gc<crate::System::Action_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>, releaseDependenciesOnFailure: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>>;
            inst fn ProvideResource_IResourceLocation1<TObject>(location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObject> = "ProvideResource";
            inst fn ProvideResource_Type__cordl_bool0(location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, desiredType: __il::Gc<crate::System::Type>, releaseDependenciesOnFailure: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle = "ProvideResource";
            inst fn ProvideResources_Action_1_0<TObject>(locations: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>, callback: __il::Gc<crate::System::Action_1<TObject>>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<TObject>>> = "ProvideResources";
            inst fn ProvideResources__cordl_bool_Action_1_1<TObject>(locations: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>, releaseDependenciesOnFailure: bool, callback: __il::Gc<crate::System::Action_1<TObject>>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<TObject>>> = "ProvideResources";
            inst fn ProvideScene_LoadSceneMode__cordl_bool_i32_0(sceneProvider: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceProviders::ISceneProvider>, location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, loadSceneMode: crate::UnityEngine::SceneManagement::LoadSceneMode, activateOnLoad: bool, priority: i32) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance> = "ProvideScene";
            inst fn ProvideScene_LoadSceneParameters_SceneReleaseMode__cordl_bool_i32_2(sceneProvider: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceProviders::ISceneProvider>, location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, loadSceneParameters: crate::UnityEngine::SceneManagement::LoadSceneParameters, releaseMode: crate::UnityEngine::ResourceManagement::ResourceProviders::SceneReleaseMode, activateOnLoad: bool, priority: i32) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance> = "ProvideScene";
            inst fn ProvideScene_LoadSceneParameters__cordl_bool_i32_1(sceneProvider: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceProviders::ISceneProvider>, location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, loadSceneParameters: crate::UnityEngine::SceneManagement::LoadSceneParameters, activateOnLoad: bool, priority: i32) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance> = "ProvideScene";
            inst fn RegisterForCallbacks();
            inst fn RegisterForDeferredCallback(op: __il::Gc<crate::UnityEngine::ResourceManagement::AsyncOperations::IAsyncOperation>, incrementRefCount: bool);
            inst fn Release(handle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle);
            inst fn ReleaseScene(sceneProvider: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceProviders::ISceneProvider>, sceneLoadHandle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance>;
            inst fn RemoveOperationFromCache(key: __il::Gc<crate::UnityEngine::ResourceManagement::Util::IOperationCacheKey>) -> bool;
            inst fn RemoveUpdateReciever(receiver: __il::Gc<crate::UnityEngine::ResourceManagement::IUpdateReceiver>);
            inst fn StartOperation_AsyncOperationBase_1_0<TObject>(operation: __il::Gc<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationBase_1<TObject>>, dependency: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObject> = "StartOperation";
            inst fn StartOperation_IAsyncOperation1(operation: __il::Gc<crate::UnityEngine::ResourceManagement::AsyncOperations::IAsyncOperation>, dependency: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle = "StartOperation";
            inst fn TransformInternalId(location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>) -> __il::Gc<__il::Il2CppString>;
            inst fn Update(unscaledDeltaTime: f32);
            inst fn __ctor_b__53_0(x: __il::Gc<crate::UnityEngine::ResourceManagement::IUpdateReceiver>) = "<.ctor>b__53_0";
            inst fn _ctor(alloc: __il::Gc<crate::UnityEngine::ResourceManagement::Util::IAllocationStrategy>) = ".ctor";
            inst fn get_Allocator() -> __il::Gc<crate::UnityEngine::ResourceManagement::Util::IAllocationStrategy>;
            inst fn get_CertificateHandlerInstance() -> __il::Gc<crate::UnityEngine::Networking::CertificateHandler>;
            inst fn get_DeferredCallbackCount() -> i32;
            inst fn get_DeferredCompleteCallbacksCount() -> i32;
            static fn get_ExceptionHandler() -> __il::Gc<crate::System::Action_2<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle, __il::Gc<crate::System::Exception>>>;
            inst fn get_InstanceOperationCount() -> i32;
            inst fn get_InternalIdTransformFunc() -> __il::Gc<crate::System::Func_2<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, __il::Gc<__il::Il2CppString>>>;
            inst fn get_OperationCacheCount() -> i32;
            inst fn get_ResourceProviders() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceProviders::IResourceProvider>>>;
            inst fn get_WebRequestOverride() -> __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Networking::UnityWebRequest>>>;
            inst fn set_Allocator(value: __il::Gc<crate::UnityEngine::ResourceManagement::Util::IAllocationStrategy>);
            inst fn set_CertificateHandlerInstance(value: __il::Gc<crate::UnityEngine::Networking::CertificateHandler>);
            static fn set_ExceptionHandler(value: __il::Gc<crate::System::Action_2<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle, __il::Gc<crate::System::Exception>>>);
            inst fn set_InternalIdTransformFunc(value: __il::Gc<crate::System::Func_2<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, __il::Gc<__il::Il2CppString>>>);
            inst fn set_WebRequestOverride(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Networking::UnityWebRequest>>>);
        }
    }
}
// The parent, `crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationBase_1<TObject>`,
// stores a type parameter, so where it ends is different for each type.
// IL2CPP puts the fields of this class right after that. `parent_fields`
// repeats the ones of the parent for Rust to find the same offsets.
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+ResourceManager+CompletedOperation_1")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement", "ResourceManager/CompletedOperation`1", feature = "UnityEngine+ResourceManagement+ResourceManager+CompletedOperation_1")]
    class ResourceManager_CompletedOperation_1<TObject>: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationBase_1<TObject>, parent_fields = 0x10 {
        __cordl_parent__Result_k__BackingField: TObject,
        __cordl_parent_m_referenceCount: i32,
        __cordl_parent_m_Status: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationStatus,
        __cordl_parent_m_Error: __il::Gc<crate::System::Exception>,
        __cordl_parent_m_RM: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>,
        __cordl_parent_m_Version: i32,
        __cordl_parent_m_DestroyedAction: __il::Gc<crate::GlobalNamespace::DelegateList_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>,
        __cordl_parent_m_CompletedActionT: __il::Gc<crate::GlobalNamespace::DelegateList_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObject>>>,
        __cordl_parent_m_OnDestroyAction: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::ResourceManagement::AsyncOperations::IAsyncOperation>>>,
        __cordl_parent_m_dependencyCompleteAction: __il::Gc<crate::System::Action_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>,
        __cordl_parent_HasExecuted: bool,
        __cordl_parent_Executed: __il::Gc<crate::System::Action>,
        __cordl_parent__IsRunning_k__BackingField: bool,
        __cordl_parent_m_taskCompletionSource: __il::Gc<crate::System::Threading::Tasks::TaskCompletionSource_1<TObject>>,
        __cordl_parent_m_taskCompletionSourceTypeless: __il::Gc<crate::System::Threading::Tasks::TaskCompletionSource_1<__il::Gc<__il::Il2CppObject>>>,
        __cordl_parent_m_InDeferredCallbackQueue: bool,
        __cordl_parent_m_UpdateCallbacks: __il::Gc<crate::GlobalNamespace::DelegateList_1<f32>>,
        __cordl_parent_m_UpdateCallback: __il::Gc<crate::System::Action_1<f32>>,
    } {
        fields {
            pub m_Success: bool,
            pub m_Exception: __il::Gc<crate::System::Exception>,
            pub m_ReleaseDependenciesOnFailure: bool,
        }
        methods {
            virtual(28) fn Execute();
            inst fn Init_Exception1(result: TObject, success: bool, exception: __il::Gc<crate::System::Exception>, releaseDependenciesOnFailure: bool) = "Init";
            inst fn Init_Il2CppString0(result: TObject, success: bool, errorMsg: __il::Gc<__il::Il2CppString>, releaseDependenciesOnFailure: bool) = "Init";
            virtual(33) fn InvokeWaitForCompletion() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(31) fn get_DebugName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+ResourceManager+DeferredCallbackRegisterRequest"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement", "ResourceManager/DeferredCallbackRegisterRequest", feature = "UnityEngine+ResourceManagement+ResourceManager+DeferredCallbackRegisterRequest")]
    struct ResourceManager_DeferredCallbackRegisterRequest {
        fields {
            pub operation: __il::Gc<crate::UnityEngine::ResourceManagement::AsyncOperations::IAsyncOperation>,
            pub incrementRefCount: bool,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+ResourceManager+DiagnosticEventType")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement", "ResourceManager/DiagnosticEventType")]
    enum ResourceManager_DiagnosticEventType: i32 {
        AsyncOperationComplete = 3i32,
        AsyncOperationCreate = 1i32,
        AsyncOperationDestroy = 5i32,
        AsyncOperationFail = 0i32,
        AsyncOperationPercentComplete = 2i32,
        AsyncOperationReferenceCount = 4i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+ResourceManager+InstanceOperation")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement", "ResourceManager/InstanceOperation", feature = "UnityEngine+ResourceManagement+ResourceManager+InstanceOperation")]
    class ResourceManager_InstanceOperation: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationBase_1<__il::Gc<crate::UnityEngine::GameObject>> {
        fields {
            pub m_dependency: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::UnityEngine::GameObject>>,
            pub m_instantiationParams: crate::UnityEngine::ResourceManagement::ResourceProviders::InstantiationParameters,
            pub m_instanceProvider: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceProviders::IInstanceProvider>,
            pub m_instance: __il::Gc<crate::UnityEngine::GameObject>,
            pub m_scene: crate::UnityEngine::SceneManagement::Scene,
        }
        methods {
            virtual(29) fn Destroy();
            virtual(28) fn Execute();
            virtual(32) fn GetDependencies(deps: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>);
            virtual(35) fn GetDownloadStatus(visited: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppObject>>>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::DownloadStatus;
            inst fn Init(rm: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>, instanceProvider: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceProviders::IInstanceProvider>, instantiationParams: crate::UnityEngine::ResourceManagement::ResourceProviders::InstantiationParameters, dependency: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::UnityEngine::GameObject>>);
            inst fn InstanceScene() -> crate::UnityEngine::SceneManagement::Scene;
            virtual(33) fn InvokeWaitForCompletion() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(31) fn get_DebugName() -> __il::Gc<__il::Il2CppString>;
            virtual(30) fn get_Progress() -> f32;
        }
    }
}

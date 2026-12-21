use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+UnityExtension+AddressablesExtensions")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension", "AddressablesExtensions", feature = "BGLib+UnityExtension+AddressablesExtensions")]
    class AddressablesExtensions: __il::Il2CppObject {
        methods {
            static fn CompleteTaskSource<T>(taskSource: __il::Gc<crate::System::Threading::Tasks::TaskCompletionSource_1<T>>, handle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<T>);
            static fn GetAssetLoadingAsyncOperationHandleOrNull<T>(runtimeKey: __il::Gc<__il::Il2CppString>) -> crate::System::Nullable_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<T>>>>;
            static fn GetAwaiter<T>(asyncOperationHandle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<T>) -> crate::System::Runtime::CompilerServices::TaskAwaiter_1<T>;
            static fn GetUniqueAssetLocations<T>(runtimeKey: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>;
            static fn LoadContent<T>(label: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Collections::Generic::IList_1<T>>;
            static fn LoadContentOperation<T>(label: __il::Gc<__il::Il2CppObject>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<T>>>;
        }
    }
}

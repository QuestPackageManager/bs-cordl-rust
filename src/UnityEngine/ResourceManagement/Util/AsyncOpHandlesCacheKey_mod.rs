use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+Util+AsyncOpHandlesCacheKey")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "AsyncOpHandlesCacheKey", feature = "UnityEngine+ResourceManagement+Util+AsyncOpHandlesCacheKey")]
    class AsyncOpHandlesCacheKey: __il::Il2CppObject {
        implements {
            crate::System::IEquatable_1<__il::Gc<crate::UnityEngine::ResourceManagement::Util::IOperationCacheKey>>,
            crate::UnityEngine::ResourceManagement::Util::IOperationCacheKey,
        }
        fields {
            pub m_Handles: __il::Gc<crate::System::Collections::Generic::HashSet_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>,
        }
        methods {
            inst fn Equals_AsyncOpHandlesCacheKey2(other: __il::Gc<crate::UnityEngine::ResourceManagement::Util::AsyncOpHandlesCacheKey>) -> bool = "Equals";
            inst fn Equals_IOperationCacheKey1(other: __il::Gc<crate::UnityEngine::ResourceManagement::Util::IOperationCacheKey>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(handles: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>);
            inst fn _ctor(handles: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>) = ".ctor";
        }
    }
}

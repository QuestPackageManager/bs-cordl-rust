use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AsyncInstantiateOperationHelper")]
cordl_type! {
    #[il2cpp("UnityEngine", "AsyncInstantiateOperationHelper", feature = "UnityEngine+AsyncInstantiateOperationHelper")]
    class AsyncInstantiateOperationHelper: __il::Il2CppObject {
        methods {
            static fn CreateAsyncInstantiateOperationResultArray(op: __il::Gc<crate::UnityEngine::AsyncInstantiateOperation>, _cordl_size: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>>;
        }
    }
}

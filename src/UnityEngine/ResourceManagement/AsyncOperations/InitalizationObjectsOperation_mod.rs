use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+AsyncOperations+InitalizationObjectsOperation"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.AsyncOperations", "InitalizationObjectsOperation", feature = "UnityEngine+ResourceManagement+AsyncOperations+InitalizationObjectsOperation")]
    class InitalizationObjectsOperation: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationBase_1<bool> {
        fields {
            pub m_RtdOp: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::UnityEngine::AddressableAssets::Initialization::ResourceManagerRuntimeData>>,
            pub m_Addressables: __il::Gc<crate::UnityEngine::AddressableAssets::AddressablesImpl>,
            pub m_DepOp: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>>,
        }
        methods {
            virtual(28) fn Execute();
            inst fn Init(rtdOp: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::UnityEngine::AddressableAssets::Initialization::ResourceManagerRuntimeData>>, addressables: __il::Gc<crate::UnityEngine::AddressableAssets::AddressablesImpl>);
            virtual(33) fn InvokeWaitForCompletion() -> bool;
            inst fn LogRuntimeWarnings(pathToBuildLogs: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New();
            inst fn _Execute_b__8_0(obj: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>>) = "<Execute>b__8_0";
            inst fn _ctor() = ".ctor";
            virtual(31) fn get_DebugName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}

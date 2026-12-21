use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AddressableAssets+CheckCatalogsOperation")]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets", "CheckCatalogsOperation", feature = "UnityEngine+AddressableAssets+CheckCatalogsOperation")]
    class CheckCatalogsOperation: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationBase_1<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>> {
        fields {
            pub m_Addressables: __il::Gc<crate::UnityEngine::AddressableAssets::AddressablesImpl>,
            pub m_LocalHashes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub m_LocatorInfos: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocatorInfo>>>,
            pub m_DepOp: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>>,
        }
        methods {
            virtual(29) fn Destroy();
            virtual(28) fn Execute();
            virtual(32) fn GetDependencies(dependencies: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>);
            virtual(33) fn InvokeWaitForCompletion() -> bool;
            ctor fn New(aa: __il::Gc<crate::UnityEngine::AddressableAssets::AddressablesImpl>);
            static fn ProcessDependentOpResults(results: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle>>, locatorInfos: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocatorInfo>>>, localHashes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>, errorString: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, success: __il::ByRefMut<bool>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>;
            inst fn Start(locatorInfos: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::AddressableAssets::ResourceLocatorInfo>>>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>>;
            inst fn _ctor(aa: __il::Gc<crate::UnityEngine::AddressableAssets::AddressablesImpl>) = ".ctor";
        }
    }
}

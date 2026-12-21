use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+AsyncOperations+GetDownloadSizeOperation"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.AsyncOperations", "GetDownloadSizeOperation", feature = "UnityEngine+ResourceManagement+AsyncOperations+GetDownloadSizeOperation")]
    class GetDownloadSizeOperation: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationBase_1<i64> {
        fields {
            pub m_Locations: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>,
            pub m_Started: bool,
        }
        methods {
            inst fn Calculate();
            virtual(28) fn Execute();
            inst fn Init(locations: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>>>, resourceManager: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>);
            virtual(33) fn InvokeWaitForCompletion() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}

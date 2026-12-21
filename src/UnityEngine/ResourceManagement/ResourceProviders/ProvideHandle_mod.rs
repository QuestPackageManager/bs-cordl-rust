use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+ResourceProviders+ProvideHandle")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceProviders", "ProvideHandle", feature = "UnityEngine+ResourceManagement+ResourceProviders+ProvideHandle")]
    struct ProvideHandle {
        fields {
            pub m_Version: i32,
            pub m_InternalOp: __il::Gc<crate::UnityEngine::ResourceManagement::AsyncOperations::IGenericProviderOperation>,
            pub m_ResourceManager: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>,
        }
        methods {
            inst fn Complete<T>(result: T, status: bool, exception: __il::Gc<crate::System::Exception>);
            inst fn GetDependencies(list: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<__il::Il2CppObject>>>);
            inst fn GetDependency<TDepObject>(index: i32) -> TDepObject;
            inst fn SetDownloadProgressCallbacks(callback: __il::Gc<crate::System::Func_1<crate::UnityEngine::ResourceManagement::AsyncOperations::DownloadStatus>>);
            inst fn SetProgressCallback(callback: __il::Gc<crate::System::Func_1<f32>>);
            inst fn SetWaitForCompletionCallback(callback: __il::Gc<crate::System::Func_1<bool>>);
            inst fn _ctor(rm: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>, op: __il::Gc<crate::UnityEngine::ResourceManagement::AsyncOperations::IGenericProviderOperation>) = ".ctor";
            inst fn get_DependencyCount() -> i32;
            inst fn get_InternalOp() -> __il::Gc<crate::UnityEngine::ResourceManagement::AsyncOperations::IGenericProviderOperation>;
            inst fn get_IsValid() -> bool;
            inst fn get_Location() -> __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>;
            inst fn get_ResourceManager() -> __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>;
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
        }
    }
}

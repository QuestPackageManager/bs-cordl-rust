use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+Util+UnityWebRequestUtilities")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "UnityWebRequestUtilities", feature = "UnityEngine+ResourceManagement+Util+UnityWebRequestUtilities")]
    class UnityWebRequestUtilities: __il::Il2CppObject {
        consts {
            k_AddressablesLogConditional: &'static str = "ADDRESSABLES_LOG_ALL";
        }
        methods {
            static fn IsAssetBundleDownloaded(op: __il::Gc<crate::UnityEngine::Networking::UnityWebRequestAsyncOperation>) -> bool;
            static fn Log(msg: __il::Gc<__il::Il2CppString>);
            static fn LogError(msg: __il::Gc<__il::Il2CppString>);
            static fn LogOperationResult(op: __il::Gc<crate::UnityEngine::AsyncOperation>);
            ctor fn New();
            static fn RequestHasErrors(webReq: __il::Gc<crate::UnityEngine::Networking::UnityWebRequest>, result: __il::ByRefMut<__il::Gc<crate::UnityEngine::ResourceManagement::Util::UnityWebRequestResult>>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}

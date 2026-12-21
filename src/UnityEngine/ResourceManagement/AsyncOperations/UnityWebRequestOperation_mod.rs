use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+AsyncOperations+UnityWebRequestOperation"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.AsyncOperations", "UnityWebRequestOperation", feature = "UnityEngine+ResourceManagement+AsyncOperations+UnityWebRequestOperation")]
    class UnityWebRequestOperation: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationBase_1<__il::Gc<crate::UnityEngine::Networking::UnityWebRequest>> {
        fields {
            pub m_UWR: __il::Gc<crate::UnityEngine::Networking::UnityWebRequest>,
        }
        methods {
            virtual(28) fn Execute();
            ctor fn New(webRequest: __il::Gc<crate::UnityEngine::Networking::UnityWebRequest>);
            inst fn _Execute_b__2_0(request: __il::Gc<crate::UnityEngine::AsyncOperation>) = "<Execute>b__2_0";
            inst fn _ctor(webRequest: __il::Gc<crate::UnityEngine::Networking::UnityWebRequest>) = ".ctor";
        }
    }
}

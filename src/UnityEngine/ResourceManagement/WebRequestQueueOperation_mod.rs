use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+WebRequestQueueOperation")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement", "WebRequestQueueOperation", feature = "UnityEngine+ResourceManagement+WebRequestQueueOperation")]
    class WebRequestQueueOperation: __il::Il2CppObject {
        fields {
            pub m_Completed: bool,
            pub Result: __il::Gc<crate::UnityEngine::Networking::UnityWebRequestAsyncOperation>,
            pub OnComplete: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Networking::UnityWebRequestAsyncOperation>>>,
            pub m_WebRequest: __il::Gc<crate::UnityEngine::Networking::UnityWebRequest>,
        }
        methods {
            inst fn Complete(asyncOp: __il::Gc<crate::UnityEngine::Networking::UnityWebRequestAsyncOperation>);
            ctor fn New(request: __il::Gc<crate::UnityEngine::Networking::UnityWebRequest>);
            inst fn _ctor(request: __il::Gc<crate::UnityEngine::Networking::UnityWebRequest>) = ".ctor";
            inst fn get_IsDone() -> bool;
            inst fn get_WebRequest() -> __il::Gc<crate::UnityEngine::Networking::UnityWebRequest>;
            inst fn set_WebRequest(value: __il::Gc<crate::UnityEngine::Networking::UnityWebRequest>);
        }
    }
}

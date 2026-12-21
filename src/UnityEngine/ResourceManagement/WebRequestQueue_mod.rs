use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+WebRequestQueue")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement", "WebRequestQueue", feature = "UnityEngine+ResourceManagement+WebRequestQueue")]
    class WebRequestQueue: __il::Il2CppObject {
        methods {
            static fn BeginWebRequest(queueOperation: __il::Gc<crate::UnityEngine::ResourceManagement::WebRequestQueueOperation>);
            static fn DequeueRequest(operation: __il::Gc<crate::UnityEngine::Networking::UnityWebRequestAsyncOperation>);
            static fn OnWebAsyncOpComplete_AsyncOperation0(operation: __il::Gc<crate::UnityEngine::AsyncOperation>) = "OnWebAsyncOpComplete";
            static fn OnWebAsyncOpComplete_UnityWebRequestAsyncOperation1(operation: __il::Gc<crate::UnityEngine::Networking::UnityWebRequestAsyncOperation>) = "OnWebAsyncOpComplete";
            static fn QueueRequest(request: __il::Gc<crate::UnityEngine::Networking::UnityWebRequest>) -> __il::Gc<crate::UnityEngine::ResourceManagement::WebRequestQueueOperation>;
            static fn SetMaxConcurrentRequests(maxRequests: i32);
            static fn WaitForRequestToBeActive(request: __il::Gc<crate::UnityEngine::ResourceManagement::WebRequestQueueOperation>, millisecondsTimeout: i32);
        }
    }
}

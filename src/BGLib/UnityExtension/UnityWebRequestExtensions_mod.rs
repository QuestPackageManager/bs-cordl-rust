use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+UnityExtension+UnityWebRequestExtensions")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension", "UnityWebRequestExtensions", feature = "BGLib+UnityExtension+UnityWebRequestExtensions")]
    class UnityWebRequestExtensions: __il::Il2CppObject {
        methods {
            static fn GetAwaiter(webRequestOperation: __il::Gc<crate::UnityEngine::Networking::UnityWebRequestAsyncOperation>) -> crate::System::Runtime::CompilerServices::TaskAwaiter_1<crate::UnityEngine::Networking::UnityWebRequest_Result>;
            static fn SendWebRequestAsync(request: __il::Gc<crate::UnityEngine::Networking::UnityWebRequest>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::UnityEngine::Networking::UnityWebRequest_Result>>;
        }
    }
}

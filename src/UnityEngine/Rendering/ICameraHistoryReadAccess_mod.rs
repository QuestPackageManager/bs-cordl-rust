use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ICameraHistoryReadAccess")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ICameraHistoryReadAccess", feature = "UnityEngine+Rendering+ICameraHistoryReadAccess")]
    interface ICameraHistoryReadAccess, contract = ICameraHistoryReadAccess_Methods {
        types {
            #[cfg(feature = "UnityEngine+Rendering+ICameraHistoryReadAccess+HistoryRequestDelegate")]
            pub HistoryRequestDelegate = crate::UnityEngine::Rendering::ICameraHistoryReadAccess_HistoryRequestDelegate;
        }
        methods {
            virtual(0) fn GetHistoryForRead<Type>() -> Type;
            virtual(1) fn add_OnGatherHistoryRequests(value: __il::Gc<crate::UnityEngine::Rendering::ICameraHistoryReadAccess_HistoryRequestDelegate>);
            virtual(2) fn remove_OnGatherHistoryRequests(value: __il::Gc<crate::UnityEngine::Rendering::ICameraHistoryReadAccess_HistoryRequestDelegate>);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+ICameraHistoryReadAccess+HistoryRequestDelegate"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ICameraHistoryReadAccess/HistoryRequestDelegate", feature = "UnityEngine+Rendering+ICameraHistoryReadAccess+HistoryRequestDelegate")]
    class ICameraHistoryReadAccess_HistoryRequestDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(historyAccess: __il::Gc<crate::UnityEngine::Rendering::IPerFrameHistoryAccessTracker>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(historyAccess: __il::Gc<crate::UnityEngine::Rendering::IPerFrameHistoryAccessTracker>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}

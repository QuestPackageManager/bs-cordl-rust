use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMAsyncRequest")]
cordl_type! {
    #[il2cpp("", "HMAsyncRequest", feature = "HMAsyncRequest")]
    class HMAsyncRequest: crate::GlobalNamespace::HMAutoincrementedRequestId {
        fields {
            pub _cancelled: bool,
            pub _cancelHander: __il::Gc<crate::GlobalNamespace::HMAsyncRequest_CancelHander>,
        }
        types {
            #[cfg(feature = "HMAsyncRequest+CancelHander")]
            pub CancelHander = crate::GlobalNamespace::HMAsyncRequest_CancelHander;
        }
        methods {
            virtual(5) fn Cancel();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_CancelHandler() -> __il::Gc<crate::GlobalNamespace::HMAsyncRequest_CancelHander>;
            inst fn get_cancelled() -> bool;
            inst fn set_CancelHandler(value: __il::Gc<crate::GlobalNamespace::HMAsyncRequest_CancelHander>);
        }
    }
}
#[cfg(feature = "cordl_class_HMAsyncRequest+CancelHander")]
cordl_type! {
    #[il2cpp("", "HMAsyncRequest/CancelHander", feature = "HMAsyncRequest+CancelHander")]
    class HMAsyncRequest_CancelHander: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(request: __il::Gc<crate::GlobalNamespace::HMAsyncRequest>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(request: __il::Gc<crate::GlobalNamespace::HMAsyncRequest>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+ContextAwareResult")]
cordl_type! {
    #[il2cpp("System.Net", "ContextAwareResult", feature = "System+Net+ContextAwareResult")]
    class ContextAwareResult: crate::System::Net::LazyAsyncResult {
        fields {
            pub _context: __il::Gc<crate::System::Threading::ExecutionContext>,
            pub _lock: __il::Gc<__il::Il2CppObject>,
            pub _flags: crate::System::Net::ContextAwareResult_StateFlags,
        }
        types {
            #[cfg(feature = "System+Net+ContextAwareResult+StateFlags")]
            pub StateFlags = crate::System::Net::ContextAwareResult_StateFlags;
        }
        methods {
            inst fn CaptureOrComplete(cachedContext: __il::ByRefMut<__il::Gc<crate::System::Threading::ExecutionContext>>, returnContext: bool) -> bool;
            virtual(9) fn Cleanup();
            inst fn CleanupInternal();
            virtual(8) fn Complete(userToken: crate::System::IntPtr);
            inst fn CompleteCallback();
            inst fn FinishPostingAsyncOp() -> bool;
            ctor fn New_Il2CppObject_Il2CppObject_AsyncCallback0(myObject: __il::Gc<__il::Il2CppObject>, myState: __il::Gc<__il::Il2CppObject>, myCallBack: __il::Gc<crate::System::AsyncCallback>);
            ctor fn New__cordl_bool__cordl_bool_Il2CppObject_Il2CppObject_AsyncCallback1(captureIdentity: bool, forceCaptureContext: bool, myObject: __il::Gc<__il::Il2CppObject>, myState: __il::Gc<__il::Il2CppObject>, myCallBack: __il::Gc<crate::System::AsyncCallback>);
            ctor fn New__cordl_bool__cordl_bool__cordl_bool_Il2CppObject_Il2CppObject_AsyncCallback2(captureIdentity: bool, forceCaptureContext: bool, threadSafeContextCopy: bool, myObject: __il::Gc<__il::Il2CppObject>, myState: __il::Gc<__il::Il2CppObject>, myCallBack: __il::Gc<crate::System::AsyncCallback>);
            inst fn SafeCaptureIdentity();
            inst fn StartPostingAsyncOp_0() -> __il::Gc<__il::Il2CppObject> = "StartPostingAsyncOp";
            inst fn StartPostingAsyncOp__cordl_bool1(lockCapture: bool) -> __il::Gc<__il::Il2CppObject> = "StartPostingAsyncOp";
            inst fn _ctor_Il2CppObject_Il2CppObject_AsyncCallback0(myObject: __il::Gc<__il::Il2CppObject>, myState: __il::Gc<__il::Il2CppObject>, myCallBack: __il::Gc<crate::System::AsyncCallback>) = ".ctor";
            inst fn _ctor__cordl_bool__cordl_bool_Il2CppObject_Il2CppObject_AsyncCallback1(captureIdentity: bool, forceCaptureContext: bool, myObject: __il::Gc<__il::Il2CppObject>, myState: __il::Gc<__il::Il2CppObject>, myCallBack: __il::Gc<crate::System::AsyncCallback>) = ".ctor";
            inst fn _ctor__cordl_bool__cordl_bool__cordl_bool_Il2CppObject_Il2CppObject_AsyncCallback2(captureIdentity: bool, forceCaptureContext: bool, threadSafeContextCopy: bool, myObject: __il::Gc<__il::Il2CppObject>, myState: __il::Gc<__il::Il2CppObject>, myCallBack: __il::Gc<crate::System::AsyncCallback>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+ContextAwareResult+StateFlags")]
cordl_type! {
    #[il2cpp("System.Net", "ContextAwareResult/StateFlags")]
    enum ContextAwareResult_StateFlags: u8 {
        CaptureContext = 2u8,
        CaptureIdentity = 1u8,
        None = 0u8,
        PostBlockFinished = 16u8,
        PostBlockStarted = 8u8,
        ThreadSafeContextCopy = 4u8,
    }
}

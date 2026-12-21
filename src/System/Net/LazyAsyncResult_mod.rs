use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+LazyAsyncResult")]
cordl_type! {
    #[il2cpp("System.Net", "LazyAsyncResult", feature = "System+Net+LazyAsyncResult")]
    class LazyAsyncResult: __il::Il2CppObject {
        implements {
            crate::System::IAsyncResult,
        }
        fields {
            pub m_AsyncObject: __il::Gc<__il::Il2CppObject>,
            pub m_AsyncState: __il::Gc<__il::Il2CppObject>,
            pub m_AsyncCallback: __il::Gc<crate::System::AsyncCallback>,
            pub m_Result: __il::Gc<__il::Il2CppObject>,
            pub m_IntCompleted: i32,
            pub m_EndCalled: bool,
            pub m_UserEvent: bool,
            pub m_Event: __il::Gc<__il::Il2CppObject>,
        }
        types {
            #[cfg(feature = "System+Net+LazyAsyncResult+ThreadContext")]
            pub ThreadContext = crate::System::Net::LazyAsyncResult_ThreadContext;
        }
        methods {
            virtual(9) fn Cleanup();
            virtual(8) fn Complete(userToken: crate::System::IntPtr);
            inst fn InternalWaitForCompletion() -> __il::Gc<__il::Il2CppObject>;
            inst fn InvokeCallback_1() = "InvokeCallback";
            inst fn InvokeCallback_Il2CppObject0(result: __il::Gc<__il::Il2CppObject>) = "InvokeCallback";
            inst fn LazilyCreateEvent(waitHandle: __il::ByRefMut<__il::Gc<crate::System::Threading::ManualResetEvent>>) -> bool;
            ctor fn New(myObject: __il::Gc<__il::Il2CppObject>, myState: __il::Gc<__il::Il2CppObject>, myCallBack: __il::Gc<crate::System::AsyncCallback>);
            inst fn ProtectedInvokeCallback(result: __il::Gc<__il::Il2CppObject>, userToken: crate::System::IntPtr);
            inst fn WaitForCompletion(snap: bool) -> __il::Gc<__il::Il2CppObject>;
            inst fn WorkerThreadComplete(state: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(myObject: __il::Gc<__il::Il2CppObject>, myState: __il::Gc<__il::Il2CppObject>, myCallBack: __il::Gc<crate::System::AsyncCallback>) = ".ctor";
            inst fn get_AsyncCallback() -> __il::Gc<crate::System::AsyncCallback>;
            inst fn get_AsyncObject() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_AsyncState() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_AsyncWaitHandle() -> __il::Gc<crate::System::Threading::WaitHandle>;
            inst fn get_CompletedSynchronously() -> bool;
            static fn get_CurrentThreadContext() -> __il::Gc<crate::System::Net::LazyAsyncResult_ThreadContext>;
            inst fn get_EndCalled() -> bool;
            inst fn get_InternalPeekCompleted() -> bool;
            inst fn get_IsCompleted() -> bool;
            inst fn set_EndCalled(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+LazyAsyncResult+ThreadContext")]
cordl_type! {
    #[il2cpp("System.Net", "LazyAsyncResult/ThreadContext", feature = "System+Net+LazyAsyncResult+ThreadContext")]
    class LazyAsyncResult_ThreadContext: __il::Il2CppObject {
        fields {
            pub m_NestedIOCount: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}

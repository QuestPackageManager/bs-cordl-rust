use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+ListenerAsyncResult")]
cordl_type! {
    #[il2cpp("System.Net", "ListenerAsyncResult", feature = "System+Net+ListenerAsyncResult")]
    class ListenerAsyncResult: __il::Il2CppObject {
        implements {
            crate::System::IAsyncResult,
        }
        fields {
            pub handle: __il::Gc<crate::System::Threading::ManualResetEvent>,
            pub synch: bool,
            pub completed: bool,
            pub cb: __il::Gc<crate::System::AsyncCallback>,
            pub state: __il::Gc<__il::Il2CppObject>,
            pub exception: __il::Gc<crate::System::Exception>,
            pub context: __il::Gc<crate::System::Net::HttpListenerContext>,
            pub locker: __il::Gc<__il::Il2CppObject>,
            pub forward: __il::Gc<crate::System::Net::ListenerAsyncResult>,
            pub EndCalled: bool,
            pub InGet: bool,
        }
        methods {
            inst fn Complete_Exception0(exc: __il::Gc<crate::System::Exception>) = "Complete";
            inst fn Complete_HttpListenerContext1(context: __il::Gc<crate::System::Net::HttpListenerContext>) = "Complete";
            inst fn Complete_HttpListenerContext__cordl_bool2(context: __il::Gc<crate::System::Net::HttpListenerContext>, synch: bool) = "Complete";
            inst fn GetContext() -> __il::Gc<crate::System::Net::HttpListenerContext>;
            static fn InvokeCallback(o: __il::Gc<__il::Il2CppObject>);
            ctor fn New(cb: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(cb: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_AsyncState() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_AsyncWaitHandle() -> __il::Gc<crate::System::Threading::WaitHandle>;
            inst fn get_CompletedSynchronously() -> bool;
            inst fn get_IsCompleted() -> bool;
        }
    }
}

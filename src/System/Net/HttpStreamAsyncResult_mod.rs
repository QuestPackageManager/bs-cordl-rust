use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+HttpStreamAsyncResult")]
cordl_type! {
    #[il2cpp("System.Net", "HttpStreamAsyncResult", feature = "System+Net+HttpStreamAsyncResult")]
    class HttpStreamAsyncResult: __il::Il2CppObject {
        implements {
            crate::System::IAsyncResult,
        }
        fields {
            pub locker: __il::Gc<__il::Il2CppObject>,
            pub handle: __il::Gc<crate::System::Threading::ManualResetEvent>,
            pub completed: bool,
            pub Buffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub Offset: i32,
            pub Count: i32,
            pub Callback: __il::Gc<crate::System::AsyncCallback>,
            pub State: __il::Gc<__il::Il2CppObject>,
            pub SynchRead: i32,
            pub Error: __il::Gc<crate::System::Exception>,
        }
        methods {
            inst fn Complete_1() = "Complete";
            inst fn Complete_Exception0(e: __il::Gc<crate::System::Exception>) = "Complete";
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_AsyncState() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_AsyncWaitHandle() -> __il::Gc<crate::System::Threading::WaitHandle>;
            inst fn get_CompletedSynchronously() -> bool;
            inst fn get_IsCompleted() -> bool;
        }
    }
}

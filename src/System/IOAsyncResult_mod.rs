use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IOAsyncResult")]
cordl_type! {
    #[il2cpp("System", "IOAsyncResult", feature = "System+IOAsyncResult")]
    class IOAsyncResult: __il::Il2CppObject, contract = IOAsyncResult_Methods {
        implements {
            crate::System::IAsyncResult,
        }
        fields {
            pub async_callback: __il::Gc<crate::System::AsyncCallback>,
            pub async_state: __il::Gc<__il::Il2CppObject>,
            pub wait_handle: __il::Gc<crate::System::Threading::ManualResetEvent>,
            pub completed_synchronously: bool,
            pub completed: bool,
        }
        methods {
            abstract(8) fn CompleteDisposed();
            inst fn Init(async_callback: __il::Gc<crate::System::AsyncCallback>, async_state: __il::Gc<__il::Il2CppObject>);
            ctor fn New_0();
            ctor fn New_AsyncCallback_Il2CppObject1(async_callback: __il::Gc<crate::System::AsyncCallback>, async_state: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_AsyncCallback_Il2CppObject1(async_callback: __il::Gc<crate::System::AsyncCallback>, async_state: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_AsyncCallback() -> __il::Gc<crate::System::AsyncCallback>;
            inst fn get_AsyncState() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_AsyncWaitHandle() -> __il::Gc<crate::System::Threading::WaitHandle>;
            inst fn get_CompletedSynchronously() -> bool;
            inst fn get_IsCompleted() -> bool;
            inst fn set_CompletedSynchronously(value: bool);
            inst fn set_IsCompleted(value: bool);
        }
    }
}

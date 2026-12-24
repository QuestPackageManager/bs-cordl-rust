use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IAsyncResult")]
cordl_type! {
    #[il2cpp("System", "IAsyncResult", feature = "System+IAsyncResult")]
    interface IAsyncResult, contract = IAsyncResult_Methods {
        methods {
            virtual(2) fn get_AsyncState() -> __il::Gc<__il::Il2CppObject>;
            virtual(1) fn get_AsyncWaitHandle() -> __il::Gc<crate::System::Threading::WaitHandle>;
            virtual(3) fn get_CompletedSynchronously() -> bool;
            virtual(0) fn get_IsCompleted() -> bool;
        }
    }
}

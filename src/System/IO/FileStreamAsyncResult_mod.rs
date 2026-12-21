use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+FileStreamAsyncResult")]
cordl_type! {
    #[il2cpp("System.IO", "FileStreamAsyncResult", feature = "System+IO+FileStreamAsyncResult")]
    class FileStreamAsyncResult: __il::Il2CppObject {
        implements {
            crate::System::IAsyncResult,
        }
        fields {
            pub state: __il::Gc<__il::Il2CppObject>,
            pub completed: bool,
            pub wh: __il::Gc<crate::System::Threading::ManualResetEvent>,
            pub cb: __il::Gc<crate::System::AsyncCallback>,
            pub completedSynch: bool,
            pub Count: i32,
            pub OriginalCount: i32,
            pub BytesRead: i32,
            pub realcb: __il::Gc<crate::System::AsyncCallback>,
        }
        methods {
            static fn CBWrapper(ares: __il::Gc<crate::System::IAsyncResult>);
            ctor fn New(cb: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(cb: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_AsyncState() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_AsyncWaitHandle() -> __il::Gc<crate::System::Threading::WaitHandle>;
            inst fn get_CompletedSynchronously() -> bool;
            inst fn get_IsCompleted() -> bool;
        }
    }
}

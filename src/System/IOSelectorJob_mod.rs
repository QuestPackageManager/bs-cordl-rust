use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IOSelectorJob")]
cordl_type! {
    #[il2cpp("System", "IOSelectorJob", feature = "System+IOSelectorJob")]
    class IOSelectorJob: __il::Il2CppObject {
        implements {
            crate::System::Threading::IThreadPoolWorkItem,
        }
        fields {
            pub operation: crate::System::IOOperation,
            pub callback: __il::Gc<crate::System::IOAsyncCallback>,
            pub state: __il::Gc<crate::System::IOAsyncResult>,
        }
        methods {
            inst fn MarkDisposed();
            ctor fn New(operation: crate::System::IOOperation, callback: __il::Gc<crate::System::IOAsyncCallback>, state: __il::Gc<crate::System::IOAsyncResult>);
            inst fn System_Threading_IThreadPoolWorkItem_ExecuteWorkItem() = "System.Threading.IThreadPoolWorkItem.ExecuteWorkItem";
            inst fn System_Threading_IThreadPoolWorkItem_MarkAborted(tae: __il::Gc<crate::System::Threading::ThreadAbortException>) = "System.Threading.IThreadPoolWorkItem.MarkAborted";
            inst fn _ctor(operation: crate::System::IOOperation, callback: __il::Gc<crate::System::IOAsyncCallback>, state: __il::Gc<crate::System::IOAsyncResult>) = ".ctor";
        }
    }
}

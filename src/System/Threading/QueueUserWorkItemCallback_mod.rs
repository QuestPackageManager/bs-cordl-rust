use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+QueueUserWorkItemCallback")]
cordl_type! {
    #[il2cpp("System.Threading", "QueueUserWorkItemCallback", feature = "System+Threading+QueueUserWorkItemCallback")]
    class QueueUserWorkItemCallback: __il::Il2CppObject {
        implements {
            crate::System::Threading::IThreadPoolWorkItem,
        }
        fields {
            pub callback: __il::Gc<crate::System::Threading::WaitCallback>,
            pub context: __il::Gc<crate::System::Threading::ExecutionContext>,
            pub state: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            ctor fn New(waitCallback: __il::Gc<crate::System::Threading::WaitCallback>, stateObj: __il::Gc<__il::Il2CppObject>, compressStack: bool, stackMark: __il::ByRefMut<crate::System::Threading::StackCrawlMark>);
            inst fn System_Threading_IThreadPoolWorkItem_ExecuteWorkItem() = "System.Threading.IThreadPoolWorkItem.ExecuteWorkItem";
            inst fn System_Threading_IThreadPoolWorkItem_MarkAborted(tae: __il::Gc<crate::System::Threading::ThreadAbortException>) = "System.Threading.IThreadPoolWorkItem.MarkAborted";
            static fn WaitCallback_Context(state: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(waitCallback: __il::Gc<crate::System::Threading::WaitCallback>, stateObj: __il::Gc<__il::Il2CppObject>, compressStack: bool, stackMark: __il::ByRefMut<crate::System::Threading::StackCrawlMark>) = ".ctor";
        }
    }
}

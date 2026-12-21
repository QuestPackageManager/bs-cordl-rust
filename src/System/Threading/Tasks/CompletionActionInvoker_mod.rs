use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+CompletionActionInvoker")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "CompletionActionInvoker", feature = "System+Threading+Tasks+CompletionActionInvoker")]
    class CompletionActionInvoker: __il::Il2CppObject {
        implements {
            crate::System::Threading::IThreadPoolWorkItem,
        }
        fields {
            pub m_action: __il::Gc<crate::System::Threading::Tasks::ITaskCompletionAction>,
            pub m_completingTask: __il::Gc<crate::System::Threading::Tasks::Task>,
        }
        methods {
            inst fn MarkAborted(e: __il::Gc<crate::System::Threading::ThreadAbortException>);
            ctor fn New(action: __il::Gc<crate::System::Threading::Tasks::ITaskCompletionAction>, completingTask: __il::Gc<crate::System::Threading::Tasks::Task>);
            inst fn System_Threading_IThreadPoolWorkItem_ExecuteWorkItem() = "System.Threading.IThreadPoolWorkItem.ExecuteWorkItem";
            inst fn _ctor(action: __il::Gc<crate::System::Threading::Tasks::ITaskCompletionAction>, completingTask: __il::Gc<crate::System::Threading::Tasks::Task>) = ".ctor";
        }
    }
}

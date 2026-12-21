use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+AwaitTaskContinuation")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "AwaitTaskContinuation", feature = "System+Threading+Tasks+AwaitTaskContinuation")]
    class AwaitTaskContinuation: crate::System::Threading::Tasks::TaskContinuation {
        implements {
            crate::System::Threading::IThreadPoolWorkItem,
        }
        fields {
            pub m_capturedContext: __il::Gc<crate::System::Threading::ExecutionContext>,
            pub m_action: __il::Gc<crate::System::Action>,
        }
        methods {
            inst fn CreateTask(action: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>, state: __il::Gc<__il::Il2CppObject>, scheduler: __il::Gc<crate::System::Threading::Tasks::TaskScheduler>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            static fn GetInvokeActionCallback() -> __il::Gc<crate::System::Threading::ContextCallback>;
            static fn InvokeAction(state: __il::Gc<__il::Il2CppObject>);
            inst fn MarkAborted(e: __il::Gc<crate::System::Threading::ThreadAbortException>);
            ctor fn New(action: __il::Gc<crate::System::Action>, flowExecutionContext: bool);
            virtual(4) fn Run(ignored: __il::Gc<crate::System::Threading::Tasks::Task>, canInlineContinuationTask: bool);
            inst fn RunCallback(callback: __il::Gc<crate::System::Threading::ContextCallback>, state: __il::Gc<__il::Il2CppObject>, currentTask: __il::ByRefMut<__il::Gc<crate::System::Threading::Tasks::Task>>);
            static fn RunOrScheduleAction(action: __il::Gc<crate::System::Action>, allowInlining: bool, currentTask: __il::ByRefMut<__il::Gc<crate::System::Threading::Tasks::Task>>);
            inst fn System_Threading_IThreadPoolWorkItem_ExecuteWorkItem() = "System.Threading.IThreadPoolWorkItem.ExecuteWorkItem";
            static fn ThrowAsyncIfNecessary(exc: __il::Gc<crate::System::Exception>);
            static fn UnsafeScheduleAction(action: __il::Gc<crate::System::Action>);
            inst fn _ctor(action: __il::Gc<crate::System::Action>, flowExecutionContext: bool) = ".ctor";
            static fn get_IsValidLocationForInlining() -> bool;
        }
    }
}

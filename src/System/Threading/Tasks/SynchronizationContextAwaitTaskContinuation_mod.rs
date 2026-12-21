use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+SynchronizationContextAwaitTaskContinuation")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "SynchronizationContextAwaitTaskContinuation", feature = "System+Threading+Tasks+SynchronizationContextAwaitTaskContinuation")]
    class SynchronizationContextAwaitTaskContinuation: crate::System::Threading::Tasks::AwaitTaskContinuation {
        fields {
            pub m_syncContext: __il::Gc<crate::System::Threading::SynchronizationContext>,
        }
        methods {
            static fn GetPostActionCallback() -> __il::Gc<crate::System::Threading::ContextCallback>;
            ctor fn New(context: __il::Gc<crate::System::Threading::SynchronizationContext>, action: __il::Gc<crate::System::Action>, flowExecutionContext: bool);
            static fn PostAction(state: __il::Gc<__il::Il2CppObject>);
            inst fn Run(ignored: __il::Gc<crate::System::Threading::Tasks::Task>, canInlineContinuationTask: bool);
            inst fn _ctor(context: __il::Gc<crate::System::Threading::SynchronizationContext>, action: __il::Gc<crate::System::Action>, flowExecutionContext: bool) = ".ctor";
        }
    }
}

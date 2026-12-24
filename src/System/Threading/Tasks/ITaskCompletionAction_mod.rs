use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+ITaskCompletionAction")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "ITaskCompletionAction", feature = "System+Threading+Tasks+ITaskCompletionAction")]
    interface ITaskCompletionAction, contract = ITaskCompletionAction_Methods {
        methods {
            virtual(0) fn Invoke(completingTask: __il::Gc<crate::System::Threading::Tasks::Task>);
            virtual(1) fn get_InvokeMayRunArbitraryCode() -> bool;
        }
    }
}

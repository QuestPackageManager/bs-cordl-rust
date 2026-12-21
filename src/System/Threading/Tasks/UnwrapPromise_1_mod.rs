use crate::__cordl::prelude::*;
// The parent, `crate::System::Threading::Tasks::Task_1<TResult>`,
// stores a type parameter, so where it ends is different for each type.
// IL2CPP puts the fields of this class right after that. `parent_fields`
// repeats the ones of the parent for Rust to find the same offsets.
#[cfg(feature = "cordl_class_System+Threading+Tasks+UnwrapPromise_1")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "UnwrapPromise`1", feature = "System+Threading+Tasks+UnwrapPromise_1")]
    class UnwrapPromise_1<TResult>: crate::System::Threading::Tasks::Task_1<TResult>, parent_fields = 0x50 {
        __cordl_parent_m_result: TResult,
    } {
        implements {
            crate::System::Threading::Tasks::ITaskCompletionAction,
        }
        fields {
            pub _state: u8,
            pub _lookForOce: bool,
        }
        methods {
            inst fn Invoke(completingTask: __il::Gc<crate::System::Threading::Tasks::Task>);
            inst fn InvokeCore(completingTask: __il::Gc<crate::System::Threading::Tasks::Task>);
            inst fn InvokeCoreAsync(completingTask: __il::Gc<crate::System::Threading::Tasks::Task>);
            ctor fn New(outerTask: __il::Gc<crate::System::Threading::Tasks::Task>, lookForOce: bool);
            inst fn ProcessCompletedOuterTask(task: __il::Gc<crate::System::Threading::Tasks::Task>);
            inst fn ProcessInnerTask(task: __il::Gc<crate::System::Threading::Tasks::Task>);
            inst fn TrySetFromTask(task: __il::Gc<crate::System::Threading::Tasks::Task>, lookForOce: bool) -> bool;
            inst fn _ctor(outerTask: __il::Gc<crate::System::Threading::Tasks::Task>, lookForOce: bool) = ".ctor";
            inst fn get_InvokeMayRunArbitraryCode() -> bool;
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+ValueTask")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "ValueTask", feature = "System+Threading+Tasks+ValueTask")]
    struct ValueTask {
        implements {
            crate::System::IEquatable_1<crate::System::Threading::Tasks::ValueTask>,
        }
        fields {
            pub _obj: __il::Gc<__il::Il2CppObject>,
            pub _token: i16,
            pub _continueOnCapturedContext: bool,
        }
        types {
            #[cfg(feature = "System+Threading+Tasks+ValueTask+ValueTaskSourceAsTask")]
            pub ValueTaskSourceAsTask = crate::System::Threading::Tasks::ValueTask_ValueTaskSourceAsTask;
        }
        methods {
            inst fn AsTask() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn ConfigureAwait(continueOnCapturedContext: bool) -> crate::System::Runtime::CompilerServices::ConfiguredValueTaskAwaitable;
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_ValueTask1(other: crate::System::Threading::Tasks::ValueTask) -> bool = "Equals";
            inst fn GetAwaiter() -> crate::System::Runtime::CompilerServices::ValueTaskAwaiter;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetTaskForValueTaskSource(t: __il::Gc<crate::System::Threading::Tasks::Sources::IValueTaskSource>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn ThrowIfCompletedUnsuccessfully();
            inst fn _ctor_IValueTaskSource_i16_1(source: __il::Gc<crate::System::Threading::Tasks::Sources::IValueTaskSource>, token: i16) = ".ctor";
            inst fn _ctor_Il2CppObject_i16__cordl_bool2(obj: __il::Gc<__il::Il2CppObject>, token: i16, continueOnCapturedContext: bool) = ".ctor";
            inst fn _ctor_Task0(task: __il::Gc<crate::System::Threading::Tasks::Task>) = ".ctor";
            static fn get_CompletedTask() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn get_IsCompleted() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Threading+Tasks+ValueTask+ValueTaskSourceAsTask")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "ValueTask/ValueTaskSourceAsTask", feature = "System+Threading+Tasks+ValueTask+ValueTaskSourceAsTask")]
    class ValueTask_ValueTaskSourceAsTask: crate::System::Threading::Tasks::Task_1<crate::System::Threading::Tasks::VoidTaskResult> {
        fields {
            pub _source: __il::Gc<crate::System::Threading::Tasks::Sources::IValueTaskSource>,
            pub _token: i16,
        }
        methods {
            ctor fn New(source: __il::Gc<crate::System::Threading::Tasks::Sources::IValueTaskSource>, token: i16);
            inst fn _ctor(source: __il::Gc<crate::System::Threading::Tasks::Sources::IValueTaskSource>, token: i16) = ".ctor";
        }
    }
}

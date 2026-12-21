use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+ValueTask_1")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "ValueTask`1", feature = "System+Threading+Tasks+ValueTask_1")]
    struct ValueTask_1<TResult> {
        implements {
            crate::System::IEquatable_1<crate::System::Threading::Tasks::ValueTask_1<TResult>>,
        }
        fields {
            pub _obj: __il::Gc<__il::Il2CppObject>,
            pub _result: TResult,
            pub _token: i16,
            pub _continueOnCapturedContext: bool,
        }
        types {
            #[cfg(feature = "System+Threading+Tasks+ValueTask_1+ValueTaskSourceAsTask")]
            pub ValueTaskSourceAsTask = crate::System::Threading::Tasks::ValueTask_1_ValueTaskSourceAsTask<TResult>;
        }
        methods {
            inst fn AsTask() -> __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>;
            inst fn ConfigureAwait(continueOnCapturedContext: bool) -> crate::System::Runtime::CompilerServices::ConfiguredValueTaskAwaitable_1<TResult>;
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_ValueTask_1_1(other: crate::System::Threading::Tasks::ValueTask_1<TResult>) -> bool = "Equals";
            inst fn GetAwaiter() -> crate::System::Runtime::CompilerServices::ValueTaskAwaiter_1<TResult>;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetTaskForValueTaskSource(t: __il::Gc<crate::System::Threading::Tasks::Sources::IValueTaskSource_1<TResult>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_IValueTaskSource_1_i16_2(source: __il::Gc<crate::System::Threading::Tasks::Sources::IValueTaskSource_1<TResult>>, token: i16) = ".ctor";
            inst fn _ctor_Il2CppObject_TResult_i16__cordl_bool3(obj: __il::Gc<__il::Il2CppObject>, result: TResult, token: i16, continueOnCapturedContext: bool) = ".ctor";
            inst fn _ctor_TResult0(result: TResult) = ".ctor";
            inst fn _ctor_Task_1_1(task: __il::Gc<crate::System::Threading::Tasks::Task_1<TResult>>) = ".ctor";
            inst fn get_IsCompleted() -> bool;
            inst fn get_IsCompletedSuccessfully() -> bool;
            inst fn get_Result() -> TResult;
        }
    }
}
// The parent, `crate::System::Threading::Tasks::Task_1<TResult>`,
// stores a type parameter, so where it ends is different for each type.
// IL2CPP puts the fields of this class right after that. `parent_fields`
// repeats the ones of the parent for Rust to find the same offsets.
#[cfg(feature = "cordl_class_System+Threading+Tasks+ValueTask_1+ValueTaskSourceAsTask")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "ValueTask`1/ValueTaskSourceAsTask", feature = "System+Threading+Tasks+ValueTask_1+ValueTaskSourceAsTask")]
    class ValueTask_1_ValueTaskSourceAsTask<TResult>: crate::System::Threading::Tasks::Task_1<TResult>, parent_fields = 0x50 {
        __cordl_parent_m_result: TResult,
    } {
        fields {
            pub _source: __il::Gc<crate::System::Threading::Tasks::Sources::IValueTaskSource_1<TResult>>,
            pub _token: i16,
        }
        methods {
            ctor fn New(source: __il::Gc<crate::System::Threading::Tasks::Sources::IValueTaskSource_1<TResult>>, token: i16);
            inst fn _ctor(source: __il::Gc<crate::System::Threading::Tasks::Sources::IValueTaskSource_1<TResult>>, token: i16) = ".ctor";
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+Sources+IValueTaskSource_1")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks.Sources", "IValueTaskSource`1", feature = "System+Threading+Tasks+Sources+IValueTaskSource_1")]
    interface IValueTaskSource_1<TResult>, contract = IValueTaskSource_1_Methods {
        methods {
            virtual(2) fn GetResult(token: i16) -> TResult;
            virtual(0) fn GetStatus(token: i16) -> crate::System::Threading::Tasks::Sources::ValueTaskSourceStatus;
            virtual(1) fn OnCompleted(continuation: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>, state: __il::Gc<__il::Il2CppObject>, token: i16, flags: crate::System::Threading::Tasks::Sources::ValueTaskSourceOnCompletedFlags);
        }
    }
}

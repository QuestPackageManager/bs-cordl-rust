use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+TaskExceptionHolder")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "TaskExceptionHolder", feature = "System+Threading+Tasks+TaskExceptionHolder")]
    class TaskExceptionHolder: __il::Il2CppObject {
        fields {
            pub m_task: __il::Gc<crate::System::Threading::Tasks::Task>,
            pub m_faultExceptions: __il::Gc<crate::System::Collections::Generic::LowLevelListWithIList_1<__il::Gc<crate::System::Runtime::ExceptionServices::ExceptionDispatchInfo>>>,
            pub m_cancellationException: __il::Gc<crate::System::Runtime::ExceptionServices::ExceptionDispatchInfo>,
            pub m_isHandled: bool,
        }
        methods {
            inst fn Add(exceptionObject: __il::Gc<__il::Il2CppObject>, representsCancellation: bool);
            inst fn AddFaultException(exceptionObject: __il::Gc<__il::Il2CppObject>);
            inst fn CreateExceptionObject(calledFromFinalizer: bool, includeThisException: __il::Gc<crate::System::Exception>) -> __il::Gc<crate::System::AggregateException>;
            virtual(1) fn Finalize();
            inst fn GetCancellationExceptionDispatchInfo() -> __il::Gc<crate::System::Runtime::ExceptionServices::ExceptionDispatchInfo>;
            inst fn GetExceptionDispatchInfos() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Runtime::ExceptionServices::ExceptionDispatchInfo>>>;
            inst fn MarkAsHandled(calledFromFinalizer: bool);
            inst fn MarkAsUnhandled();
            ctor fn New(task: __il::Gc<crate::System::Threading::Tasks::Task>);
            inst fn SetCancellationException(exceptionObject: __il::Gc<__il::Il2CppObject>);
            static fn ShouldFailFastOnUnobservedException() -> bool;
            inst fn _ctor(task: __il::Gc<crate::System::Threading::Tasks::Task>) = ".ctor";
            inst fn get_ContainsFaultList() -> bool;
        }
    }
}

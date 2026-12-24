use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SyncBackgroundCommand_1")]
cordl_type! {
    #[il2cpp("", "SyncBackgroundCommand`1", feature = "SyncBackgroundCommand_1")]
    class SyncBackgroundCommand_1<T>: __il::Il2CppObject, contract = SyncBackgroundCommand_1_Methods {
        implements {
            crate::GlobalNamespace::IBackgroundCommand,
        }
        fields {
            pub _taskCompletionSource: __il::Gc<crate::System::Threading::Tasks::TaskCompletionSource_1<T>>,
        }
        methods {
            inst fn Execute() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            abstract(5) fn ExecuteInternal() -> T;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_resultTask() -> __il::Gc<crate::System::Threading::Tasks::Task_1<T>>;
        }
    }
}

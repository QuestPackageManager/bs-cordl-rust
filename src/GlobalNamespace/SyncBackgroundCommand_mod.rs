use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SyncBackgroundCommand")]
cordl_type! {
    #[il2cpp("", "SyncBackgroundCommand", feature = "SyncBackgroundCommand")]
    class SyncBackgroundCommand: __il::Il2CppObject, contract = SyncBackgroundCommand_Methods {
        implements {
            crate::GlobalNamespace::IBackgroundCommand,
        }
        fields {
            pub _taskCompletionSource: __il::Gc<crate::System::Threading::Tasks::TaskCompletionSource_1<i32>>,
        }
        methods {
            inst fn Execute() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            abstract(5) fn ExecuteInternal();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_resultTask() -> __il::Gc<crate::System::Threading::Tasks::Task>;
        }
    }
}

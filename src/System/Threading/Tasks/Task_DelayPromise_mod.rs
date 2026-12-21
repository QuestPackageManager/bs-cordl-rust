use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+Task+DelayPromise")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "Task/DelayPromise", feature = "System+Threading+Tasks+Task+DelayPromise")]
    class Task_DelayPromise: crate::System::Threading::Tasks::Task_1<crate::System::Threading::Tasks::VoidTaskResult> {
        fields {
            pub Token: crate::System::Threading::CancellationToken,
            pub Registration: crate::System::Threading::CancellationTokenRegistration,
            pub Timer: __il::Gc<crate::System::Threading::Timer>,
        }
        methods {
            inst fn Complete();
            ctor fn New(token: crate::System::Threading::CancellationToken);
            inst fn _ctor(token: crate::System::Threading::CancellationToken) = ".ctor";
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGNet+Core+DefaultTaskUtility")]
cordl_type! {
    #[il2cpp("BGNet.Core", "DefaultTaskUtility", feature = "BGNet+Core+DefaultTaskUtility")]
    class DefaultTaskUtility: __il::Il2CppObject {
        implements {
            crate::BGNet::Core::ITaskUtility,
        }
        methods {
            inst fn CancellationTokenWithDelay(timeSpan: crate::System::TimeSpan) -> crate::System::Threading::CancellationToken;
            inst fn ContinueWith<T1, T2>(task: __il::Gc<crate::System::Threading::Tasks::Task_1<T1>>, continuation: __il::Gc<crate::System::Func_2<__il::Gc<crate::System::Threading::Tasks::Task_1<T1>>, __il::Gc<crate::System::Threading::Tasks::Task_1<T2>>>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<T2>>;
            inst fn Delay(timeSpan: crate::System::TimeSpan, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New();
            inst fn Run_Action0(action: __il::Gc<crate::System::Action>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "Run";
            inst fn Run_Func_1_1(func: __il::Gc<crate::System::Func_1<__il::Gc<crate::System::Threading::Tasks::Task>>>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "Run";
            inst fn Run_Func_1_2<T>(func: __il::Gc<crate::System::Func_1<T>>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<T>> = "Run";
            inst fn Wait_Task0(task: __il::Gc<crate::System::Threading::Tasks::Task>) = "Wait";
            inst fn Wait_Task_1_1<T>(task: __il::Gc<crate::System::Threading::Tasks::Task_1<T>>) -> T = "Wait";
            inst fn _ctor() = ".ctor";
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGNet+Core+ITaskUtility")]
cordl_type! {
    #[il2cpp("BGNet.Core", "ITaskUtility", feature = "BGNet+Core+ITaskUtility")]
    interface ITaskUtility, contract = ITaskUtility_Methods {
        methods {
            virtual(7) fn CancellationTokenWithDelay(timeSpan: crate::System::TimeSpan) -> crate::System::Threading::CancellationToken;
            virtual(3) fn ContinueWith<T1, T2>(task: __il::Gc<crate::System::Threading::Tasks::Task_1<T1>>, continuation: __il::Gc<crate::System::Func_2<__il::Gc<crate::System::Threading::Tasks::Task_1<T1>>, __il::Gc<crate::System::Threading::Tasks::Task_1<T2>>>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<T2>>;
            virtual(0) fn Delay(timeSpan: crate::System::TimeSpan, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(4) fn Run_Action0(action: __il::Gc<crate::System::Action>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "Run";
            virtual(5) fn Run_Func_1_1(func: __il::Gc<crate::System::Func_1<__il::Gc<crate::System::Threading::Tasks::Task>>>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "Run";
            virtual(6) fn Run_Func_1_2<T>(func: __il::Gc<crate::System::Func_1<T>>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<T>> = "Run";
            virtual(1) fn Wait_Task0(task: __il::Gc<crate::System::Threading::Tasks::Task>) = "Wait";
            virtual(2) fn Wait_Task_1_1<T>(task: __il::Gc<crate::System::Threading::Tasks::Task_1<T>>) -> T = "Wait";
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IStandaloneMonobehavior")]
cordl_type! {
    #[il2cpp("", "IStandaloneMonobehavior", feature = "IStandaloneMonobehavior")]
    interface IStandaloneMonobehavior, contract = IStandaloneMonobehavior_Methods {
        methods {
            virtual(2) fn RunAsync(runner: __il::Gc<crate::GlobalNamespace::IStandaloneThreadRunner>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(3) fn Stop();
            virtual(0) fn WhenReady(action: __il::Gc<crate::System::Action>);
            virtual(1) fn WhenReadyAsync(action: __il::Gc<crate::System::Func_1<__il::Gc<crate::System::Threading::Tasks::Task>>>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
        }
    }
}

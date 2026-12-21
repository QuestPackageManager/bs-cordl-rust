use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StandaloneMonobehaviorExtensions")]
cordl_type! {
    #[il2cpp("", "StandaloneMonobehaviorExtensions", feature = "StandaloneMonobehaviorExtensions")]
    class StandaloneMonobehaviorExtensions: __il::Il2CppObject {
        methods {
            static fn Dispatch(standaloneMonoBehavior: __il::Gc<crate::GlobalNamespace::IStandaloneMonobehavior>, action: __il::Gc<crate::System::Action>);
            static fn DispatchAsync(standaloneMonoBehavior: __il::Gc<crate::GlobalNamespace::IStandaloneMonobehavior>, action: __il::Gc<crate::System::Func_1<__il::Gc<crate::System::Threading::Tasks::Task>>>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
        }
    }
}

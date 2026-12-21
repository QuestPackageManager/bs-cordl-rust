use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_BGLib+AppFlow+Initialization+CustomizableEnvironmentCommandLineArgsProvider"
)]
cordl_type! {
    #[il2cpp("BGLib.AppFlow.Initialization", "CustomizableEnvironmentCommandLineArgsProvider", feature = "BGLib+AppFlow+Initialization+CustomizableEnvironmentCommandLineArgsProvider")]
    class CustomizableEnvironmentCommandLineArgsProvider: __il::Il2CppObject {
        methods {
            static fn GetCommandLineArgs() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
        }
    }
}

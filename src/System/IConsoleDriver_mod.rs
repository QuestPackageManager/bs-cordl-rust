use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IConsoleDriver")]
cordl_type! {
    #[il2cpp("System", "IConsoleDriver", feature = "System+IConsoleDriver")]
    interface IConsoleDriver, contract = IConsoleDriver_Methods {
        methods {
            virtual(0) fn ReadKey(intercept: bool) -> crate::System::ConsoleKeyInfo;
        }
    }
}

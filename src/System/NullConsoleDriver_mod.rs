use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+NullConsoleDriver")]
cordl_type! {
    #[il2cpp("System", "NullConsoleDriver", feature = "System+NullConsoleDriver")]
    class NullConsoleDriver: __il::Il2CppObject {
        implements {
            crate::System::IConsoleDriver,
        }
        methods {
            ctor fn New();
            inst fn ReadKey(intercept: bool) -> crate::System::ConsoleKeyInfo;
            inst fn _ctor() = ".ctor";
        }
    }
}

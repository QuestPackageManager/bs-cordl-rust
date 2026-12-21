use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MemoryUsageConsoleCommand")]
cordl_type! {
    #[il2cpp("", "MemoryUsageConsoleCommand", feature = "MemoryUsageConsoleCommand")]
    class MemoryUsageConsoleCommand: crate::GlobalNamespace::ConsoleCommandBase {
        consts {
            kBytesPerMebibyte: f64 = 1048576f64;
            kMegabytesPerMebibyte: f64 = 1.048576f64;
        }
        methods {
            virtual(9) fn ExecuteAsync(messages: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::ConsoleMessage>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            ctor fn New();
            static fn ToMebibytes(bytes: i64) -> f64;
            inst fn _ctor() = ".ctor";
            virtual(7) fn get_commandName() -> __il::Gc<__il::Il2CppString>;
            virtual(8) fn get_description() -> __il::Gc<__il::Il2CppString>;
        }
    }
}

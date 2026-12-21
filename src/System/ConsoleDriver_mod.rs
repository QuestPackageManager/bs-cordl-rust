use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ConsoleDriver")]
cordl_type! {
    #[il2cpp("System", "ConsoleDriver", feature = "System+ConsoleDriver")]
    class ConsoleDriver: __il::Il2CppObject {
        methods {
            static fn CreateNullConsoleDriver() -> __il::Gc<crate::System::IConsoleDriver>;
            static fn CreateTermInfoDriver(term: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::IConsoleDriver>;
            static fn CreateWindowsConsoleDriver() -> __il::Gc<crate::System::IConsoleDriver>;
            static fn InternalKeyAvailable(ms_timeout: i32) -> i32;
            static fn Isatty(handle: crate::System::IntPtr) -> bool;
            static fn ReadKey(intercept: bool) -> crate::System::ConsoleKeyInfo;
            static fn SetEcho(wantEcho: bool) -> bool;
            static fn TtySetup(keypadXmit: __il::Gc<__il::Il2CppString>, teardown: __il::Gc<__il::Il2CppString>, control_characters: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u8>>>, address: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool;
            static fn get_IsConsole() -> bool;
        }
    }
}

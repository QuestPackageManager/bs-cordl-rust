use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Console")]
cordl_type! {
    #[il2cpp("System", "Console", feature = "System+Console")]
    class Console: __il::Il2CppObject {
        types {
            #[cfg(feature = "System+Console+WindowsConsole")]
            pub WindowsConsole = crate::System::Console_WindowsConsole;
        }
        methods {
            static fn DoConsoleCancelEvent();
            static fn Open(handle: crate::System::IntPtr, access: crate::System::IO::FileAccess, bufferSize: i32) -> __il::Gc<crate::System::IO::Stream>;
            static fn OpenStandardError(bufferSize: i32) -> __il::Gc<crate::System::IO::Stream>;
            static fn OpenStandardInput(bufferSize: i32) -> __il::Gc<crate::System::IO::Stream>;
            static fn OpenStandardOutput(bufferSize: i32) -> __il::Gc<crate::System::IO::Stream>;
            static fn ReadKey_0() -> crate::System::ConsoleKeyInfo = "ReadKey";
            static fn ReadKey__cordl_bool1(intercept: bool) -> crate::System::ConsoleKeyInfo = "ReadKey";
            static fn SetError(newError: __il::Gc<crate::System::IO::TextWriter>);
            static fn SetOut(newOut: __il::Gc<crate::System::IO::TextWriter>);
            static fn SetupStreams(inputEncoding: __il::Gc<crate::System::Text::Encoding>, outputEncoding: __il::Gc<crate::System::Text::Encoding>);
            static fn WriteLine_Il2CppObject1(format: __il::Gc<__il::Il2CppString>, arg0: __il::Gc<__il::Il2CppObject>) = "WriteLine";
            static fn WriteLine_Il2CppObject_Il2CppObject_Il2CppObject2(format: __il::Gc<__il::Il2CppString>, arg0: __il::Gc<__il::Il2CppObject>, arg1: __il::Gc<__il::Il2CppObject>, arg2: __il::Gc<__il::Il2CppObject>) = "WriteLine";
            static fn WriteLine_Il2CppString0(value: __il::Gc<__il::Il2CppString>) = "WriteLine";
            static fn get_Error() -> __il::Gc<crate::System::IO::TextWriter>;
            static fn get_InputEncoding() -> __il::Gc<crate::System::Text::Encoding>;
            static fn get_Out() -> __il::Gc<crate::System::IO::TextWriter>;
            static fn get_OutputEncoding() -> __il::Gc<crate::System::Text::Encoding>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Console+WindowsConsole")]
cordl_type! {
    #[il2cpp("System", "Console/WindowsConsole", feature = "System+Console+WindowsConsole")]
    class Console_WindowsConsole: __il::Il2CppObject {
        types {
            #[cfg(feature = "System+Console+WindowsConsole+WindowsCancelHandler")]
            pub WindowsCancelHandler = crate::System::Console_WindowsConsole_WindowsCancelHandler;
        }
        methods {
            static fn DoWindowsConsoleCancelEvent(keyCode: i32) -> bool;
            static fn GetConsoleCP() -> i32;
            static fn GetConsoleOutputCP() -> i32;
            static fn GetInputCodePage() -> i32;
            static fn GetOutputCodePage() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_System+Console+WindowsConsole+WindowsCancelHandler")]
cordl_type! {
    #[il2cpp("System", "Console/WindowsConsole/WindowsCancelHandler", feature = "System+Console+WindowsConsole+WindowsCancelHandler")]
    class Console_WindowsConsole_WindowsCancelHandler: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(keyCode: i32) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}

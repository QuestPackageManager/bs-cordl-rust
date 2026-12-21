use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+WindowsConsoleDriver")]
cordl_type! {
    #[il2cpp("System", "WindowsConsoleDriver", feature = "System+WindowsConsoleDriver")]
    class WindowsConsoleDriver: __il::Il2CppObject {
        implements {
            crate::System::IConsoleDriver,
        }
        fields {
            pub inputHandle: crate::System::IntPtr,
            pub outputHandle: crate::System::IntPtr,
            pub defaultAttribute: i16,
        }
        methods {
            static fn GetConsoleScreenBufferInfo(handle: crate::System::IntPtr, info: __il::ByRefMut<crate::System::ConsoleScreenBufferInfo>) -> bool;
            static fn GetStdHandle(handle: crate::System::Handles) -> crate::System::IntPtr;
            static fn IsModifierKey(virtualKeyCode: i16) -> bool;
            ctor fn New();
            static fn ReadConsoleInput(handle: crate::System::IntPtr, record: __il::ByRefMut<crate::System::InputRecord>, length: i32, nread: __il::ByRefMut<i32>) -> bool;
            inst fn ReadKey(intercept: bool) -> crate::System::ConsoleKeyInfo;
            inst fn _ctor() = ".ctor";
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+EventWaitHandle")]
cordl_type! {
    #[il2cpp("System.Threading", "EventWaitHandle", feature = "System+Threading+EventWaitHandle")]
    class EventWaitHandle: crate::System::Threading::WaitHandle {
        methods {
            ctor fn New_Il2CppString1(initialState: bool, mode: crate::System::Threading::EventResetMode, name: __il::Gc<__il::Il2CppString>);
            ctor fn New__cordl_bool_EventResetMode0(initialState: bool, mode: crate::System::Threading::EventResetMode);
            inst fn Reset() -> bool;
            inst fn Set() -> bool;
            inst fn _ctor_Il2CppString1(initialState: bool, mode: crate::System::Threading::EventResetMode, name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor__cordl_bool_EventResetMode0(initialState: bool, mode: crate::System::Threading::EventResetMode) = ".ctor";
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+ExceptionHelper")]
cordl_type! {
    #[il2cpp("System.Net", "ExceptionHelper", feature = "System+Net+ExceptionHelper")]
    class ExceptionHelper: __il::Il2CppObject {
        methods {
            static fn get_MethodNotImplementedException() -> __il::Gc<crate::System::NotImplementedException>;
            static fn get_PropertyNotImplementedException() -> __il::Gc<crate::System::NotImplementedException>;
            static fn get_PropertyNotSupportedException() -> __il::Gc<crate::System::NotSupportedException>;
            static fn get_RequestAbortedException() -> __il::Gc<crate::System::Net::WebException>;
            static fn get_TimeoutException() -> __il::Gc<crate::System::Net::WebException>;
        }
    }
}

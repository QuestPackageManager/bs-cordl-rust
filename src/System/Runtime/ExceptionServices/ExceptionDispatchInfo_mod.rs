use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+ExceptionServices+ExceptionDispatchInfo")]
cordl_type! {
    #[il2cpp("System.Runtime.ExceptionServices", "ExceptionDispatchInfo", feature = "System+Runtime+ExceptionServices+ExceptionDispatchInfo")]
    class ExceptionDispatchInfo: __il::Il2CppObject {
        fields {
            pub m_Exception: __il::Gc<crate::System::Exception>,
            pub m_stackTrace: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            static fn Capture(source: __il::Gc<crate::System::Exception>) -> __il::Gc<crate::System::Runtime::ExceptionServices::ExceptionDispatchInfo>;
            ctor fn New(exception: __il::Gc<crate::System::Exception>);
            inst fn Throw_0() = "Throw";
            static fn Throw_Exception1(source: __il::Gc<crate::System::Exception>) = "Throw";
            inst fn _ctor(exception: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn get_BinaryStackTraceArray() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_SourceException() -> __il::Gc<crate::System::Exception>;
        }
    }
}

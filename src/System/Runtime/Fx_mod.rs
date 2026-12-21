use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Fx")]
cordl_type! {
    #[il2cpp("System.Runtime", "Fx", feature = "System+Runtime+Fx")]
    class Fx: __il::Il2CppObject {
        types {
            #[cfg(feature = "System+Runtime+Fx+FatalInternalException")]
            pub FatalInternalException = crate::System::Runtime::Fx_FatalInternalException;
            #[cfg(feature = "System+Runtime+Fx+InternalException")]
            pub InternalException = crate::System::Runtime::Fx_InternalException;
        }
        methods {
            static fn InitializeTracing() -> __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>;
            static fn IsFatal(exception: __il::Gc<crate::System::Exception>) -> bool;
            static fn UpdateLevel_1() = "UpdateLevel";
            static fn UpdateLevel_EtwDiagnosticTrace0(trace: __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>) = "UpdateLevel";
            static fn get_Exception() -> __il::Gc<crate::System::Runtime::ExceptionTrace>;
            static fn get_Trace() -> __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Runtime+Fx+FatalInternalException")]
cordl_type! {
    #[il2cpp("System.Runtime", "Fx/FatalInternalException", feature = "System+Runtime+Fx+FatalInternalException")]
    class Fx_FatalInternalException: crate::System::Runtime::Fx_InternalException {
        methods {
            ctor fn New(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Runtime+Fx+InternalException")]
cordl_type! {
    #[il2cpp("System.Runtime", "Fx/InternalException", feature = "System+Runtime+Fx+InternalException")]
    class Fx_InternalException: crate::System::SystemException {
        methods {
            ctor fn New(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}

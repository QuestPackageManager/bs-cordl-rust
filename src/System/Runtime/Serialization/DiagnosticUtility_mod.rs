use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+DiagnosticUtility")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "DiagnosticUtility", feature = "System+Runtime+Serialization+DiagnosticUtility")]
    class DiagnosticUtility: __il::Il2CppObject {
        types {
            #[cfg(feature = "System+Runtime+Serialization+DiagnosticUtility+DiagnosticTrace")]
            pub DiagnosticTrace = crate::System::Runtime::Serialization::DiagnosticUtility_DiagnosticTrace;
            #[cfg(feature = "System+Runtime+Serialization+DiagnosticUtility+ExceptionUtility")]
            pub ExceptionUtility = crate::System::Runtime::Serialization::DiagnosticUtility_ExceptionUtility;
        }
    }
}
#[cfg(feature = "cordl_class_System+Runtime+Serialization+DiagnosticUtility+DiagnosticTrace")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "DiagnosticUtility/DiagnosticTrace", feature = "System+Runtime+Serialization+DiagnosticUtility+DiagnosticTrace")]
    class DiagnosticUtility_DiagnosticTrace: __il::Il2CppObject {
        methods {
            static fn TraceEvent(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Runtime+Serialization+DiagnosticUtility+ExceptionUtility")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "DiagnosticUtility/ExceptionUtility", feature = "System+Runtime+Serialization+DiagnosticUtility+ExceptionUtility")]
    class DiagnosticUtility_ExceptionUtility: __il::Il2CppObject {
        methods {
            static fn ThrowHelper(e: __il::Gc<crate::System::Exception>, _cordl_type: crate::System::Diagnostics::TraceEventType) -> __il::Gc<crate::System::Exception>;
            static fn ThrowHelperArgumentNull(arg: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Exception>;
            static fn ThrowHelperCallback(e: __il::Gc<crate::System::Exception>) -> __il::Gc<crate::System::Exception>;
            static fn ThrowHelperError(e: __il::Gc<crate::System::Exception>) -> __il::Gc<crate::System::Exception>;
            static fn ThrowHelperFatal(msg: __il::Gc<__il::Il2CppString>, e: __il::Gc<crate::System::Exception>) -> __il::Gc<crate::System::Exception>;
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+Common+ADP")]
cordl_type! {
    #[il2cpp("System.Data.Common", "ADP", feature = "System+Data+Common+ADP")]
    class ADP: __il::Il2CppObject {
        methods {
            static fn Argument(error: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::ArgumentException>;
            static fn ArgumentOutOfRange_Il2CppString0(parameterName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::ArgumentOutOfRangeException> = "ArgumentOutOfRange";
            static fn ArgumentOutOfRange_Il2CppString1(message: __il::Gc<__il::Il2CppString>, parameterName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::ArgumentOutOfRangeException> = "ArgumentOutOfRange";
            static fn InvalidAcceptRejectRule(value: crate::System::Data::AcceptRejectRule) -> __il::Gc<crate::System::ArgumentOutOfRangeException>;
            static fn InvalidEnumerationValue(_cordl_type: __il::Gc<crate::System::Type>, value: i32) -> __il::Gc<crate::System::ArgumentOutOfRangeException>;
            static fn InvalidMissingSchemaAction(value: crate::System::Data::MissingSchemaAction) -> __il::Gc<crate::System::ArgumentOutOfRangeException>;
            static fn InvalidOperation(error: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::InvalidOperationException>;
            static fn InvalidRule(value: crate::System::Data::Rule) -> __il::Gc<crate::System::ArgumentOutOfRangeException>;
            static fn InvalidSeekOrigin(parameterName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Exception>;
            static fn IsCatchableExceptionType(e: __il::Gc<crate::System::Exception>) -> bool;
            static fn IsCatchableOrSecurityExceptionType(e: __il::Gc<crate::System::Exception>) -> bool;
            static fn NotSupported(error: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::NotSupportedException>;
            static fn TraceException(trace: __il::Gc<__il::Il2CppString>, e: __il::Gc<crate::System::Exception>);
            static fn TraceExceptionAsReturnValue(e: __il::Gc<crate::System::Exception>);
            static fn TraceExceptionWithoutRethrow(e: __il::Gc<crate::System::Exception>);
            static fn WrongType(got: __il::Gc<crate::System::Type>, expected: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Exception>;
        }
    }
}

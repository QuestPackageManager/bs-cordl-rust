use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ThrowHelper")]
cordl_type! {
    #[il2cpp("System", "ThrowHelper", feature = "System+ThrowHelper")]
    class ThrowHelper: __il::Il2CppObject {
        methods {
            static fn CreateArgumentException_DestinationTooShort() -> __il::Gc<crate::System::Exception>;
            static fn CreateArgumentNullException(argument: crate::System::ExceptionArgument) -> __il::Gc<crate::System::Exception>;
            static fn CreateArgumentOutOfRangeException_0() -> __il::Gc<crate::System::Exception> = "CreateArgumentOutOfRangeException";
            static fn CreateArgumentOutOfRangeException_ExceptionArgument1(argument: crate::System::ExceptionArgument) -> __il::Gc<crate::System::Exception> = "CreateArgumentOutOfRangeException";
            static fn CreateArrayTypeMismatchException() -> __il::Gc<crate::System::Exception>;
            static fn CreateIndexOutOfRangeException() -> __il::Gc<crate::System::Exception>;
            static fn CreateObjectDisposedException_ArrayMemoryPoolBuffer() -> __il::Gc<crate::System::Exception>;
            static fn CreateThrowNotSupportedException() -> __il::Gc<crate::System::Exception>;
            static fn GetAddingDuplicateWithKeyArgumentException(key: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::ArgumentException>;
            static fn GetArgumentException(resource: crate::System::ExceptionResource) -> __il::Gc<crate::System::ArgumentException>;
            static fn GetArgumentName(argument: crate::System::ExceptionArgument) -> __il::Gc<__il::Il2CppString>;
            static fn GetArgumentNullException(argument: crate::System::ExceptionArgument) -> __il::Gc<crate::System::ArgumentNullException>;
            static fn GetArgumentOutOfRangeException_ExceptionResource1(argument: crate::System::ExceptionArgument, resource: crate::System::ExceptionResource) -> __il::Gc<crate::System::ArgumentOutOfRangeException> = "GetArgumentOutOfRangeException";
            static fn GetArgumentOutOfRangeException_Il2CppString0(argument: crate::System::ExceptionArgument, resource: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::ArgumentOutOfRangeException> = "GetArgumentOutOfRangeException";
            static fn GetArraySegmentCtorValidationFailedException(array: __il::Gc<crate::System::Array>, offset: i32, count: i32) -> __il::Gc<crate::System::Exception>;
            static fn GetInvalidOperationException(str: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::InvalidOperationException>;
            static fn GetKeyNotFoundException(key: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Collections::Generic::KeyNotFoundException>;
            static fn GetResourceName(resource: crate::System::ExceptionResource) -> __il::Gc<__il::Il2CppString>;
            static fn IfNullAndNullsAreIllegalThenThrow<T>(value: __il::Gc<__il::Il2CppObject>, argName: crate::System::ExceptionArgument);
            static fn ThrowAddingDuplicateWithKeyArgumentException(key: __il::Gc<__il::Il2CppObject>);
            static fn ThrowArgumentException_Argument_InvalidArrayType();
            static fn ThrowArgumentException_DestinationTooShort();
            static fn ThrowArgumentException_ExceptionArgument1(resource: crate::System::ExceptionResource, argument: crate::System::ExceptionArgument) = "ThrowArgumentException";
            static fn ThrowArgumentException_ExceptionResource0(resource: crate::System::ExceptionResource) = "ThrowArgumentException";
            static fn ThrowArgumentNullException(argument: crate::System::ExceptionArgument);
            static fn ThrowArgumentOutOfRangeException_0() = "ThrowArgumentOutOfRangeException";
            static fn ThrowArgumentOutOfRangeException_ExceptionArgument1(argument: crate::System::ExceptionArgument) = "ThrowArgumentOutOfRangeException";
            static fn ThrowArgumentOutOfRangeException_ExceptionArgument_ExceptionResource2(argument: crate::System::ExceptionArgument, resource: crate::System::ExceptionResource) = "ThrowArgumentOutOfRangeException";
            static fn ThrowArgumentOutOfRange_IndexException();
            static fn ThrowArraySegmentCtorValidationFailedExceptions(array: __il::Gc<crate::System::Array>, offset: i32, count: i32);
            static fn ThrowArrayTypeMismatchException();
            static fn ThrowCountArgumentOutOfRange_ArgumentOutOfRange_Count();
            static fn ThrowIndexArgumentOutOfRange_NeedNonNegNumException();
            static fn ThrowIndexOutOfRangeException();
            static fn ThrowInvalidOperationException(resource: crate::System::ExceptionResource);
            static fn ThrowInvalidOperationException_ConcurrentOperationsNotSupported();
            static fn ThrowInvalidOperationException_InvalidOperation_EnumEnded();
            static fn ThrowInvalidOperationException_InvalidOperation_EnumFailedVersion();
            static fn ThrowInvalidOperationException_InvalidOperation_EnumNotStarted();
            static fn ThrowInvalidOperationException_InvalidOperation_EnumOpCantHappen();
            static fn ThrowInvalidOperationException_InvalidOperation_NoValue();
            static fn ThrowInvalidTypeWithPointersNotSupported(targetType: __il::Gc<crate::System::Type>);
            static fn ThrowKeyNotFoundException(key: __il::Gc<__il::Il2CppObject>);
            static fn ThrowNotSupportedException_0() = "ThrowNotSupportedException";
            static fn ThrowNotSupportedException_ExceptionResource1(resource: crate::System::ExceptionResource) = "ThrowNotSupportedException";
            static fn ThrowObjectDisposedException_ArrayMemoryPoolBuffer();
            static fn ThrowSerializationException(resource: crate::System::ExceptionResource);
            static fn ThrowStartIndexArgumentOutOfRange_ArgumentOutOfRange_Index();
            static fn ThrowValueArgumentOutOfRange_NeedNonNegNumException();
            static fn ThrowWrongKeyTypeArgumentException(key: __il::Gc<__il::Il2CppObject>, targetType: __il::Gc<crate::System::Type>);
            static fn ThrowWrongValueTypeArgumentException(value: __il::Gc<__il::Il2CppObject>, targetType: __il::Gc<crate::System::Type>);
        }
    }
}

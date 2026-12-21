use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Exception")]
cordl_type! {
    #[il2cpp("System", "Exception", feature = "System+Exception")]
    class Exception: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub _className: __il::Gc<__il::Il2CppString>,
            pub _message: __il::Gc<__il::Il2CppString>,
            pub _data: __il::Gc<crate::System::Collections::IDictionary>,
            pub _innerException: __il::Gc<crate::System::Exception>,
            pub _helpURL: __il::Gc<__il::Il2CppString>,
            pub _stackTrace: __il::Gc<__il::Il2CppObject>,
            pub _stackTraceString: __il::Gc<__il::Il2CppString>,
            pub _remoteStackTraceString: __il::Gc<__il::Il2CppString>,
            pub _remoteStackIndex: i32,
            pub _dynamicMethods: __il::Gc<__il::Il2CppObject>,
            pub _HResult: i32,
            pub _source: __il::Gc<__il::Il2CppString>,
            pub _safeSerializationManager: __il::Gc<crate::System::Runtime::Serialization::SafeSerializationManager>,
            pub captured_traces: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Diagnostics::StackTrace>>>,
            pub native_trace_ips: __il::Gc<__il::Il2CppArray<crate::System::IntPtr>>,
            pub caught_in_unmanaged: i32,
        }
        consts {
            _COMPlusExceptionCode: i32 = -532462766i32;
        }
        types {
            #[cfg(feature = "System+Exception+ExceptionMessageKind")]
            pub ExceptionMessageKind = crate::System::Exception_ExceptionMessageKind;
        }
        methods {
            inst fn FixRemotingException() -> __il::Gc<crate::System::Exception>;
            inst fn GetClassName() -> __il::Gc<__il::Il2CppString>;
            static fn GetMessageFromNativeResources(kind: crate::System::Exception_ExceptionMessageKind) -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn GetStackTrace(needFileInfo: bool) -> __il::Gc<__il::Il2CppString>;
            inst fn GetType() -> __il::Gc<crate::System::Type>;
            inst fn Init();
            ctor fn New_0();
            ctor fn New_Il2CppString1(message: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Exception2(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>);
            ctor fn New_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn OnDeserialized(context: crate::System::Runtime::Serialization::StreamingContext);
            static fn ReportUnhandledException(exception: __il::Gc<crate::System::Exception>);
            inst fn RestoreExceptionDispatchInfo(exceptionDispatchInfo: __il::Gc<crate::System::Runtime::ExceptionServices::ExceptionDispatchInfo>);
            inst fn SetErrorCode(hr: i32);
            inst fn StripFileInfo(stackTrace: __il::Gc<__il::Il2CppString>, isRemoteStackTrace: bool) -> __il::Gc<__il::Il2CppString>;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString__cordl_bool__cordl_bool1(needFileLineInfo: bool, needMessage: bool) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Exception2(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            virtual(6) fn get_Data() -> __il::Gc<crate::System::Collections::IDictionary>;
            inst fn get_HResult() -> i32;
            inst fn get_InnerException() -> __il::Gc<crate::System::Exception>;
            virtual(5) fn get_Message() -> __il::Gc<__il::Il2CppString>;
            virtual(9) fn get_Source() -> __il::Gc<__il::Il2CppString>;
            virtual(8) fn get_StackTrace() -> __il::Gc<__il::Il2CppString>;
            inst fn set_HResult(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_System+Exception+ExceptionMessageKind")]
cordl_type! {
    #[il2cpp("System", "Exception/ExceptionMessageKind")]
    enum Exception_ExceptionMessageKind: i32 {
        OutOfMemory = 3i32,
        ThreadAbort = 1i32,
        ThreadInterrupted = 2i32,
    }
}

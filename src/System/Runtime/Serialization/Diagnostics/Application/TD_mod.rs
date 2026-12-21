use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Diagnostics+Application+TD")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Diagnostics.Application", "TD", feature = "System+Runtime+Serialization+Diagnostics+Application+TD")]
    class TD: __il::Il2CppObject {
        methods {
            static fn CreateEventDescriptors();
            static fn DCDeserializeWithSurrogateStart(SurrogateType: __il::Gc<__il::Il2CppString>);
            static fn DCDeserializeWithSurrogateStartIsEnabled() -> bool;
            static fn DCDeserializeWithSurrogateStop();
            static fn DCDeserializeWithSurrogateStopIsEnabled() -> bool;
            static fn DCGenReaderStart(Kind: __il::Gc<__il::Il2CppString>, TypeName: __il::Gc<__il::Il2CppString>);
            static fn DCGenReaderStartIsEnabled() -> bool;
            static fn DCGenReaderStop();
            static fn DCGenReaderStopIsEnabled() -> bool;
            static fn DCGenWriterStart(Kind: __il::Gc<__il::Il2CppString>, TypeName: __il::Gc<__il::Il2CppString>);
            static fn DCGenWriterStartIsEnabled() -> bool;
            static fn DCGenWriterStop();
            static fn DCGenWriterStopIsEnabled() -> bool;
            static fn DCResolverResolve(TypeName: __il::Gc<__il::Il2CppString>);
            static fn DCResolverResolveIsEnabled() -> bool;
            static fn DCSerializeWithSurrogateStart(SurrogateType: __il::Gc<__il::Il2CppString>);
            static fn DCSerializeWithSurrogateStartIsEnabled() -> bool;
            static fn DCSerializeWithSurrogateStop();
            static fn DCSerializeWithSurrogateStopIsEnabled() -> bool;
            static fn EnsureEventDescriptors();
            static fn ImportKnownTypesStart();
            static fn ImportKnownTypesStartIsEnabled() -> bool;
            static fn ImportKnownTypesStop();
            static fn ImportKnownTypesStopIsEnabled() -> bool;
            static fn IsEtwEventEnabled(eventIndex: i32) -> bool;
            static fn ReaderQuotaExceeded(param0: __il::Gc<__il::Il2CppString>);
            static fn ReaderQuotaExceededIsEnabled() -> bool;
            static fn WriteEtwEvent_Il2CppString0(eventIndex: i32, eventParam0: __il::Gc<crate::System::Runtime::Diagnostics::EventTraceActivity>, eventParam1: __il::Gc<__il::Il2CppString>, eventParam2: __il::Gc<__il::Il2CppString>) -> bool = "WriteEtwEvent";
            static fn WriteEtwEvent_Il2CppString_Il2CppString2(eventIndex: i32, eventParam0: __il::Gc<crate::System::Runtime::Diagnostics::EventTraceActivity>, eventParam1: __il::Gc<__il::Il2CppString>, eventParam2: __il::Gc<__il::Il2CppString>, eventParam3: __il::Gc<__il::Il2CppString>) -> bool = "WriteEtwEvent";
            static fn WriteEtwEvent_i32_EventTraceActivity_Il2CppString1(eventIndex: i32, eventParam0: __il::Gc<crate::System::Runtime::Diagnostics::EventTraceActivity>, eventParam1: __il::Gc<__il::Il2CppString>) -> bool = "WriteEtwEvent";
        }
    }
}

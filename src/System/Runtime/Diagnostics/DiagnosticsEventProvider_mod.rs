use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Diagnostics+DiagnosticsEventProvider")]
cordl_type! {
    #[il2cpp("System.Runtime.Diagnostics", "DiagnosticsEventProvider", feature = "System+Runtime+Diagnostics+DiagnosticsEventProvider")]
    class DiagnosticsEventProvider: __il::Il2CppObject, contract = DiagnosticsEventProvider_Methods {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub etwCallback: __il::Gc<crate::System::Runtime::Interop::UnsafeNativeMethods_EtwEnableCallback>,
            pub traceRegistrationHandle: i64,
            pub currentTraceLevel: u8,
            pub anyKeywordMask: i64,
            pub allKeywordMask: i64,
            pub isProviderEnabled: bool,
            pub providerId: crate::System::Guid,
            pub isDisposed: i32,
        }
        types {
            #[cfg(feature = "System+Runtime+Diagnostics+DiagnosticsEventProvider+WriteEventErrorCode")]
            pub WriteEventErrorCode = crate::System::Runtime::Diagnostics::DiagnosticsEventProvider_WriteEventErrorCode;
        }
        methods {
            inst fn Deregister();
            inst fn Dispose_0() = "Dispose";
            virtual(5) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn EtwEnableCallBack(sourceId: __il::ByRef<crate::System::Guid>, isEnabled: i32, setLevel: u8, anyKeyword: i64, allKeyword: i64, filterData: __il::Gc<__il::Il2CppObject>, callbackContext: __il::Gc<__il::Il2CppObject>);
            inst fn EtwRegister();
            virtual(1) fn Finalize();
            inst fn IsEnabled_0() -> bool = "IsEnabled";
            inst fn IsEnabled_u8_i64_1(level: u8, keywords: i64) -> bool = "IsEnabled";
            inst fn IsEventEnabled(eventDescriptor: __il::ByRefMut<crate::System::Runtime::Diagnostics::EventDescriptor>) -> bool;
            ctor fn New(providerGuid: crate::System::Guid);
            abstract(6) fn OnControllerCommand();
            static fn SetActivityId(id: __il::ByRefMut<crate::System::Guid>);
            static fn SetLastError(error: i32);
            inst fn WriteEvent_Il2CppString0(eventDescriptor: __il::ByRefMut<crate::System::Runtime::Diagnostics::EventDescriptor>, eventTraceActivity: __il::Gc<crate::System::Runtime::Diagnostics::EventTraceActivity>, data: __il::Gc<__il::Il2CppString>) -> bool = "WriteEvent";
            inst fn WriteEvent_i32_IntPtr1(eventDescriptor: __il::ByRefMut<crate::System::Runtime::Diagnostics::EventDescriptor>, eventTraceActivity: __il::Gc<crate::System::Runtime::Diagnostics::EventTraceActivity>, dataCount: i32, data: crate::System::IntPtr) -> bool = "WriteEvent";
            inst fn _ctor(providerGuid: crate::System::Guid) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Runtime+Diagnostics+DiagnosticsEventProvider+WriteEventErrorCode"
)]
cordl_type! {
    #[il2cpp("System.Runtime.Diagnostics", "DiagnosticsEventProvider/WriteEventErrorCode")]
    enum DiagnosticsEventProvider_WriteEventErrorCode: i32 {
        EventTooBig = 2i32,
        NoError = 0i32,
        NoFreeBuffers = 1i32,
    }
}

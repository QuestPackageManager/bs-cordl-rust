use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Interop+UnsafeNativeMethods")]
cordl_type! {
    #[il2cpp("System.Runtime.Interop", "UnsafeNativeMethods", feature = "System+Runtime+Interop+UnsafeNativeMethods")]
    class UnsafeNativeMethods: __il::Il2CppObject {
        types {
            #[cfg(feature = "System+Runtime+Interop+UnsafeNativeMethods+EtwEnableCallback")]
            pub EtwEnableCallback = crate::System::Runtime::Interop::UnsafeNativeMethods_EtwEnableCallback;
            #[cfg(feature = "System+Runtime+Interop+UnsafeNativeMethods+EventData")]
            pub EventData = crate::System::Runtime::Interop::UnsafeNativeMethods_EventData;
        }
        methods {
            static fn EventActivityIdControl(ControlCode: i32, ActivityId: __il::ByRefMut<crate::System::Guid>) -> u32;
            static fn EventEnabled(registrationHandle: i64, eventDescriptor: __il::ByRef<crate::System::Runtime::Diagnostics::EventDescriptor>) -> bool;
            static fn EventRegister(providerId: __il::ByRef<crate::System::Guid>, enableCallback: __il::Gc<crate::System::Runtime::Interop::UnsafeNativeMethods_EtwEnableCallback>, callbackContext: __il::Gc<__il::Il2CppObject>, registrationHandle: __il::ByRefMut<i64>) -> u32;
            static fn EventUnregister(registrationHandle: i64) -> u32;
            static fn EventWrite(registrationHandle: i64, eventDescriptor: __il::ByRef<crate::System::Runtime::Diagnostics::EventDescriptor>, userDataCount: u32, userData: __il::Gc<__il::Il2CppObject>) -> u32;
            static fn RegisterEventSource(uncServerName: __il::Gc<__il::Il2CppString>, sourceName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Runtime::Interop::SafeEventLogWriteHandle>;
            static fn ReportEvent(hEventLog: __il::Gc<crate::System::Runtime::InteropServices::SafeHandle>, _cordl_type: u16, category: u16, eventID: u32, userSID: __il::Gc<__il::Il2CppArray<u8>>, numStrings: u16, dataLen: u32, strings: crate::System::Runtime::InteropServices::HandleRef, rawData: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Runtime+Interop+UnsafeNativeMethods+EtwEnableCallback")]
cordl_type! {
    #[il2cpp("System.Runtime.Interop", "UnsafeNativeMethods/EtwEnableCallback", feature = "System+Runtime+Interop+UnsafeNativeMethods+EtwEnableCallback")]
    class UnsafeNativeMethods_EtwEnableCallback: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(sourceId: __il::ByRef<crate::System::Guid>, isEnabled: i32, level: u8, matchAnyKeywords: i64, matchAllKeywords: i64, filterData: __il::Gc<__il::Il2CppObject>, callbackContext: __il::Gc<__il::Il2CppObject>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Runtime+Interop+UnsafeNativeMethods+EventData")]
cordl_type! {
    #[il2cpp("System.Runtime.Interop", "UnsafeNativeMethods/EventData", feature = "System+Runtime+Interop+UnsafeNativeMethods+EventData")]
    struct UnsafeNativeMethods_EventData, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<16, u64>,
        }
        accessors {
            safe fn DataPointer, set_DataPointer: u64 = 0x0;
            safe fn Size, set_Size: u32 = 0x8;
            safe fn Reserved, set_Reserved: i32 = 0xc;
        }
    }
}

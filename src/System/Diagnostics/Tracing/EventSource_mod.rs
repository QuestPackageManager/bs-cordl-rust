use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+Tracing+EventSource")]
cordl_type! {
    #[il2cpp("System.Diagnostics.Tracing", "EventSource", feature = "System+Diagnostics+Tracing+EventSource")]
    class EventSource: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        types {
            #[cfg(feature = "System+Diagnostics+Tracing+EventSource+EventData")]
            pub EventData = crate::System::Diagnostics::Tracing::EventSource_EventData;
        }
        methods {
            inst fn Dispose_0() = "Dispose";
            virtual(5) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            virtual(1) fn Finalize();
            inst fn IsEnabled_0() -> bool = "IsEnabled";
            inst fn IsEnabled_EventLevel_EventKeywords1(level: crate::System::Diagnostics::Tracing::EventLevel, keywords: crate::System::Diagnostics::Tracing::EventKeywords) -> bool = "IsEnabled";
            ctor fn New_0();
            ctor fn New_Guid_Il2CppString2(eventSourceGuid: crate::System::Guid, eventSourceName: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString1(eventSourceName: __il::Gc<__il::Il2CppString>);
            inst fn WriteEventCore(eventId: i32, eventDataCount: i32, data: __il::Gc<__il::Il2CppObject>);
            inst fn WriteEvent_Il2CppArray7(eventId: i32, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "WriteEvent";
            inst fn WriteEvent_Il2CppString2(eventId: i32, arg1: __il::Gc<__il::Il2CppString>) = "WriteEvent";
            inst fn WriteEvent_Il2CppString_Il2CppString_Il2CppString8(eventId: i32, arg1: __il::Gc<__il::Il2CppString>, arg2: __il::Gc<__il::Il2CppString>, arg3: __il::Gc<__il::Il2CppString>) = "WriteEvent";
            inst fn WriteEvent_i32_0(eventId: i32) = "WriteEvent";
            inst fn WriteEvent_i32_1(eventId: i32, arg1: i32) = "WriteEvent";
            inst fn WriteEvent_i32_i32_3(eventId: i32, arg1: i32, arg2: i32) = "WriteEvent";
            inst fn WriteEvent_i32_i32_i32_4(eventId: i32, arg1: i32, arg2: i32, arg3: i32) = "WriteEvent";
            inst fn WriteEvent_i64_5(eventId: i32, arg1: i64) = "WriteEvent";
            inst fn WriteEvent_i64_Il2CppString6(eventId: i32, arg1: i64, arg2: __il::Gc<__il::Il2CppString>) = "WriteEvent";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Guid_Il2CppString2(eventSourceGuid: crate::System::Guid, eventSourceName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString1(eventSourceName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn set_Name(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Diagnostics+Tracing+EventSource+EventData")]
cordl_type! {
    #[il2cpp("System.Diagnostics.Tracing", "EventSource/EventData", feature = "System+Diagnostics+Tracing+EventSource+EventData")]
    struct EventSource_EventData {
        fields {
            pub _DataPointer_k__BackingField: crate::System::IntPtr,
            pub _Size_k__BackingField: i32,
            pub _Reserved_k__BackingField: i32,
        }
        methods {
            inst fn set_DataPointer(value: crate::System::IntPtr);
            inst fn set_Reserved(value: i32);
            inst fn set_Size(value: i32);
        }
    }
}

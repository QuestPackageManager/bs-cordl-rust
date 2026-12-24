use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+TraceFilter")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "TraceFilter", feature = "System+Diagnostics+TraceFilter")]
    class TraceFilter: __il::Il2CppObject, contract = TraceFilter_Methods {
        methods {
            abstract(4) fn ShouldTrace_Il2CppArray_Il2CppObject_Il2CppArray0(cache: __il::Gc<crate::System::Diagnostics::TraceEventCache>, source: __il::Gc<__il::Il2CppString>, eventType: crate::System::Diagnostics::TraceEventType, id: i32, formatOrMessage: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, data1: __il::Gc<__il::Il2CppObject>, data: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> bool = "ShouldTrace";
            inst fn ShouldTrace_TraceEventCache_Il2CppString_TraceEventType_i32_Il2CppString1(cache: __il::Gc<crate::System::Diagnostics::TraceEventCache>, source: __il::Gc<__il::Il2CppString>, eventType: crate::System::Diagnostics::TraceEventType, id: i32, formatOrMessage: __il::Gc<__il::Il2CppString>) -> bool = "ShouldTrace";
        }
    }
}

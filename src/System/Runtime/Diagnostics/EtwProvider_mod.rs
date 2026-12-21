use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Diagnostics+EtwProvider")]
cordl_type! {
    #[il2cpp("System.Runtime.Diagnostics", "EtwProvider", feature = "System+Runtime+Diagnostics+EtwProvider")]
    class EtwProvider: crate::System::Runtime::Diagnostics::DiagnosticsEventProvider {
        fields {
            pub invokeControllerCallback: __il::Gc<crate::System::Action>,
            pub end2EndActivityTracingEnabled: bool,
        }
        methods {
            ctor fn New(id: crate::System::Guid);
            virtual(6) fn OnControllerCommand();
            inst fn SetEnd2EndActivityTracingEnabled(isEnd2EndActivityTracingEnabled: bool);
            inst fn WriteEvent_ByRefMut_EventTraceActivity_Il2CppString_Il2CppString0(eventDescriptor: __il::ByRefMut<crate::System::Runtime::Diagnostics::EventDescriptor>, eventTraceActivity: __il::Gc<crate::System::Runtime::Diagnostics::EventTraceActivity>, value1: __il::Gc<__il::Il2CppString>, value2: __il::Gc<__il::Il2CppString>) -> bool = "WriteEvent";
            inst fn WriteEvent_Il2CppString1(eventDescriptor: __il::ByRefMut<crate::System::Runtime::Diagnostics::EventDescriptor>, eventTraceActivity: __il::Gc<crate::System::Runtime::Diagnostics::EventTraceActivity>, value1: __il::Gc<__il::Il2CppString>, value2: __il::Gc<__il::Il2CppString>, value3: __il::Gc<__il::Il2CppString>) -> bool = "WriteEvent";
            inst fn WriteEvent_Il2CppString_Il2CppString2(eventDescriptor: __il::ByRefMut<crate::System::Runtime::Diagnostics::EventDescriptor>, eventTraceActivity: __il::Gc<crate::System::Runtime::Diagnostics::EventTraceActivity>, value1: __il::Gc<__il::Il2CppString>, value2: __il::Gc<__il::Il2CppString>, value3: __il::Gc<__il::Il2CppString>, value4: __il::Gc<__il::Il2CppString>) -> bool = "WriteEvent";
            inst fn _ctor(id: crate::System::Guid) = ".ctor";
            inst fn get_ControllerCallBack() -> __il::Gc<crate::System::Action>;
            inst fn set_ControllerCallBack(value: __il::Gc<crate::System::Action>);
        }
    }
}

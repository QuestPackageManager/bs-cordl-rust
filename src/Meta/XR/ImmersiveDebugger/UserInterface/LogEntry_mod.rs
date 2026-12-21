use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+LogEntry")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface", "LogEntry", feature = "Meta+XR+ImmersiveDebugger+UserInterface+LogEntry")]
    class LogEntry: __il::Il2CppObject {
        fields {
            pub _Label_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Callstack_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Severity_k__BackingField: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::SeverityEntry>,
            pub _Count_k__BackingField: i32,
            pub _Line_k__BackingField: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::ProxyConsoleLine>,
        }
        methods {
            inst fn DisplayDetails();
            ctor fn New();
            inst fn Setup(label: __il::Gc<__il::Il2CppString>, callstack: __il::Gc<__il::Il2CppString>, severity: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::SeverityEntry>);
            inst fn _ctor() = ".ctor";
            inst fn get_Callstack() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Count() -> i32;
            inst fn get_Label() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Line() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::ProxyConsoleLine>;
            static fn get_OnDisplayDetails() -> __il::Gc<crate::System::Action_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::LogEntry>>>;
            inst fn get_Severity() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::SeverityEntry>;
            inst fn get_Shown() -> bool;
            inst fn set_Callstack(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Count(value: i32);
            inst fn set_Label(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Line(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::ProxyConsoleLine>);
            static fn set_OnDisplayDetails(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::LogEntry>>>);
            inst fn set_Severity(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::SeverityEntry>);
        }
    }
}

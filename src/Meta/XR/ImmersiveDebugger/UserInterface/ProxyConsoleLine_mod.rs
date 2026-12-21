use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+ProxyConsoleLine")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface", "ProxyConsoleLine", feature = "Meta+XR+ImmersiveDebugger+UserInterface+ProxyConsoleLine")]
    class ProxyConsoleLine: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ProxyController_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::ConsoleLine>> {
        fields {
            pub _Entry_k__BackingField: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::LogEntry>,
        }
        methods {
            virtual(4) fn Fill();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Entry() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::LogEntry>;
            inst fn set_Entry(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::LogEntry>);
        }
    }
}

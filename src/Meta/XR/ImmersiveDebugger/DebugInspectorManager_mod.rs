use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+DebugInspectorManager")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger", "DebugInspectorManager", feature = "Meta+XR+ImmersiveDebugger+DebugInspectorManager")]
    class DebugInspectorManager: crate::Meta::XR::ImmersiveDebugger::Manager::DebugManagerAddon_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugInspectorManager>> {
        fields {
            pub _inspectors: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugInspector>>>,
        }
        methods {
            static fn FetchCategory(attribute: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>) -> crate::Meta::XR::ImmersiveDebugger::Manager::Category;
            ctor fn New();
            virtual(5) fn OnReadyInternal();
            inst fn ProcessInspector(inspector: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugInspector>);
            inst fn RegisterInspector(inspector: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugInspector>);
            inst fn UnprocessInspector(inspector: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugInspector>);
            inst fn UnregisterInspector(inspector: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugInspector>);
            inst fn UpdateCategory(attribute: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>, inspector: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugInspector>);
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_Method() -> crate::Meta::XR::ImmersiveDebugger::Telemetry_Method;
        }
    }
}

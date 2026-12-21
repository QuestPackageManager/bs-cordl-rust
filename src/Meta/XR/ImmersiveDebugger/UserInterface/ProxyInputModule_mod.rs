use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+ProxyInputModule")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface", "ProxyInputModule", feature = "Meta+XR+ImmersiveDebugger+UserInterface+ProxyInputModule")]
    class ProxyInputModule: __il::Il2CppObject {
        fields {
            pub _owner: __il::Gc<crate::UnityEngine::GameObject>,
            pub _cursor: __il::Gc<crate::GlobalNamespace::OVRCursor>,
            pub _eventSystem: __il::Gc<crate::UnityEngine::EventSystems::EventSystem>,
            pub _InputModule_k__BackingField: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::PanelInputModule>,
        }
        methods {
            ctor fn New(owner: __il::Gc<crate::UnityEngine::GameObject>, cursor: __il::Gc<crate::GlobalNamespace::OVRCursor>);
            inst fn Refresh() -> bool;
            inst fn SearchForEventSystem();
            inst fn SetupEventSystem(eventSystem: __il::Gc<crate::UnityEngine::EventSystems::EventSystem>);
            inst fn SetupInputModule(inputModule: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::PanelInputModule>);
            inst fn _ctor(owner: __il::Gc<crate::UnityEngine::GameObject>, cursor: __il::Gc<crate::GlobalNamespace::OVRCursor>) = ".ctor";
            inst fn get_InputModule() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::PanelInputModule>;
            inst fn set_InputModule(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::PanelInputModule>);
        }
    }
}

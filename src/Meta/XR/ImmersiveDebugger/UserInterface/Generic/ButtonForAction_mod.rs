use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Generic+ButtonForAction")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface.Generic", "ButtonForAction", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Generic+ButtonForAction")]
    class ButtonForAction: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ButtonWithLabel, marker = UnityObject {
        fields {
            pub _hook: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::ActionHook>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Action() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::ActionHook>;
            inst fn set_Action(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::ActionHook>);
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Generic+ToggleForGizmo")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface.Generic", "ToggleForGizmo", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Generic+ToggleForGizmo")]
    class ToggleForGizmo: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Toggle, marker = UnityObject {
        fields {
            pub _hook: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::GizmoHook>,
        }
        methods {
            ctor fn New();
            virtual(5) fn Setup(owner: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>);
            inst fn _Setup_b__4_0() = "<Setup>b__4_0";
            inst fn _ctor() = ".ctor";
            inst fn get_Hook() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::GizmoHook>;
            inst fn set_Hook(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::GizmoHook>);
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+IMember")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface", "IMember", feature = "Meta+XR+ImmersiveDebugger+UserInterface+IMember")]
    interface IMember, contract = IMember_Methods {
        methods {
            virtual(2) fn GetAction() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::ActionHook>;
            virtual(0) fn GetGizmo() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::GizmoHook>;
            virtual(4) fn GetTweak() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::Tweak>;
            virtual(6) fn GetWatch() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::Watch>;
            virtual(3) fn RegisterAction(action: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::ActionHook>);
            virtual(8) fn RegisterEnum(tweak: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::TweakEnum>);
            virtual(1) fn RegisterGizmo(gizmo: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::GizmoHook>);
            virtual(9) fn RegisterTexture(watch: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::WatchTexture>);
            virtual(5) fn RegisterTweak(tweak: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::Tweak>);
            virtual(7) fn RegisterWatch(watch: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::Watch>);
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Member")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface", "Member", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Member")]
    class Member: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller, marker = UnityObject {
        implements {
            crate::Meta::XR::ImmersiveDebugger::UserInterface::IMember,
        }
        fields {
            pub _title: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Label>,
            pub _description: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::TextArea>,
            pub _flex: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Flex>,
            pub _valueFlex: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Flex>,
            pub _verticalFlex: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Flex>,
            pub _values: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Values>,
            pub _action: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ButtonForAction>,
            pub _slider: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Slider>,
            pub _switch: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Switch>,
            pub _gizmo: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ToggleForGizmo>,
            pub _pill: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Background>,
            pub _pillBackgroundStyle: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>,
            pub _defaultPillColor: crate::UnityEngine::Color,
            pub _transparentPillColor: crate::UnityEngine::Color,
        }
        methods {
            inst fn AddSlider(tweak: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::Tweak>);
            inst fn AddToggle(tweak: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::Tweak>);
            inst fn GetAction() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::ActionHook>;
            inst fn GetGizmo() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::GizmoHook>;
            inst fn GetTweak() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::Tweak>;
            inst fn GetWatch() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::Watch>;
            ctor fn New();
            virtual(4) fn OnTransparencyChanged();
            inst fn RegisterAction(action: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::ActionHook>);
            inst fn RegisterDescriptor();
            inst fn RegisterEnum(tweak: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::TweakEnum>);
            inst fn RegisterGizmo(gizmo: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::GizmoHook>);
            inst fn RegisterTexture(watchTexture: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::WatchTexture>);
            inst fn RegisterTweak(tweak: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::Tweak>);
            inst fn RegisterWatch(watch: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::Watch>);
            virtual(5) fn Setup(owner: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>);
            inst fn _AddToggle_b__37_0() = "<AddToggle>b__37_0";
            inst fn _ctor() = ".ctor";
            inst fn get_Description() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Title() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Description(value: __il::Gc<__il::Il2CppString>);
            inst fn set_PillColor(value: crate::UnityEngine::Color);
            inst fn set_PillStyle(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>);
            inst fn set_Title(value: __il::Gc<__il::Il2CppString>);
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+DebugInterface")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface", "DebugInterface", feature = "Meta+XR+ImmersiveDebugger+UserInterface+DebugInterface")]
    class DebugInterface: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Interface, marker = UnityObject {
        fields {
            pub _bar: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::DebugBar>,
            pub _showAllButton: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Toggle>,
            pub _followButton: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Toggle>,
            pub _rotateButton: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Toggle>,
            pub _opacityButton: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Toggle>,
            pub _distanceButton: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Toggle>,
            pub _inspectorPanel: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::InspectorPanel>,
            pub _console: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Console>,
            pub _distanceToggleIndex: i32,
            pub _distanceOptionSize: i32,
        }
        methods {
            virtual(12) fn Awake();
            inst fn IsInspectorPanelVisible() -> bool;
            ctor fn New();
            inst fn SetTransparencyRecursive(controller: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>, transparent: bool);
            inst fn ToggleDistances();
            inst fn ToggleFollowRotation();
            inst fn ToggleFollowTranslation();
            inst fn Update();
            inst fn UpdateVisibility();
            inst fn _Awake_b__20_0() = "<Awake>b__20_0";
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_FollowOverride() -> bool;
            inst fn get_OpacityOverride() -> bool;
            virtual(10) fn get_RotateOverride() -> bool;
            virtual(9) fn set_FollowOverride(value: bool);
            inst fn set_OpacityOverride(value: bool);
            virtual(11) fn set_RotateOverride(value: bool);
        }
    }
}

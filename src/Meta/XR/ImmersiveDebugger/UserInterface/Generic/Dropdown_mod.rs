use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Generic+Dropdown")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface.Generic", "Dropdown", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Generic+Dropdown")]
    class Dropdown: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller, marker = UnityObject {
        fields {
            pub _flex: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Flex>,
            pub _tweak: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::TweakEnum>,
            pub _baseLabel: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ButtonWithLabel>,
            pub _background: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Background>,
            pub _requestBackgroundUpdate: bool,
            pub _rootLayoutStyle: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::LayoutStyle>,
            pub _inspectorPanel: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::InspectorPanel>,
            pub _previousScrollPosition: f32,
            pub _backgroundImageStyle: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>,
        }
        methods {
            inst fn AppendValue(data: __il::Gc<__il::Il2CppString>);
            inst fn HideDropdownItems();
            ctor fn New();
            inst fn OnDropdownClick();
            inst fn OnMenuItemClick(menuItem: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::DropdownMenuItem>);
            virtual(4) fn OnTransparencyChanged();
            inst fn SetDropdownMenuVisibility(visible: bool);
            virtual(5) fn Setup(owner: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>);
            inst fn SetupDropdownList();
            inst fn SetupMenu(tweak: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::TweakEnum>);
            inst fn Update();
            inst fn UpdateScrollPosition(dropdownIsShowing: bool) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn _ctor() = ".ctor";
            inst fn get_DefaultHeight() -> f32;
            inst fn get_IsMenuVisible() -> bool;
            inst fn get_Label() -> __il::Gc<__il::Il2CppString>;
            inst fn set_BackgroundStyle(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>);
            inst fn set_Label(value: __il::Gc<__il::Il2CppString>);
        }
    }
}

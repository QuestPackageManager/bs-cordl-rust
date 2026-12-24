use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Generic+DropdownMenuItem")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface.Generic", "DropdownMenuItem", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Generic+DropdownMenuItem")]
    class DropdownMenuItem: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ButtonWithLabel, marker = UnityObject {
        fields {
            pub _dropdown: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Dropdown>,
        }
        methods {
            ctor fn New();
            virtual(8) fn OnPointerClick();
            inst fn RegisterDropdownSourceMenu(dropdown: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Dropdown>);
            virtual(5) fn Setup(owner: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>);
            inst fn _ctor() = ".ctor";
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Generic+InteractableController"
)]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface.Generic", "InteractableController", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Generic+InteractableController")]
    class InteractableController: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller, marker = UnityObject {
        fields {
            pub _handler: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::PointerHandler>,
            pub _hover: bool,
        }
        methods {
            ctor fn New();
            virtual(10) fn OnDisable();
            virtual(9) fn OnHoverChanged();
            virtual(8) fn OnPointerClick();
            inst fn OnPointerEnter();
            inst fn OnPointerExit();
            inst fn PlayHaptics(hapticsClip: __il::Gc<crate::GlobalNamespace::OVRHapticsClip>);
            virtual(5) fn Setup(owner: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>);
            inst fn _ctor() = ".ctor";
            inst fn get_Hover() -> bool;
            inst fn set_Hover(value: bool);
        }
    }
}

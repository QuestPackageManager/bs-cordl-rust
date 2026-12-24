use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Generic+Toggle")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface.Generic", "Toggle", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Generic+Toggle")]
    class Toggle: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ButtonWithIcon, marker = UnityObject {
        fields {
            pub _state: bool,
            pub _StateChanged_k__BackingField: __il::Gc<crate::System::Action_1<bool>>,
        }
        methods {
            ctor fn New();
            inst fn OnStateChanged();
            inst fn ToggleState();
            virtual(11) fn UpdateBackground();
            virtual(12) fn UpdateIcon();
            inst fn _ctor() = ".ctor";
            inst fn get_State() -> bool;
            inst fn get_StateChanged() -> __il::Gc<crate::System::Action_1<bool>>;
            inst fn set_State(value: bool);
            inst fn set_StateChanged(value: __il::Gc<crate::System::Action_1<bool>>);
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Generic+ToggleWithLabel")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface.Generic", "ToggleWithLabel", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Generic+ToggleWithLabel")]
    class ToggleWithLabel: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ButtonWithLabel, marker = UnityObject {
        fields {
            pub _state: bool,
            pub _StateChanged_k__BackingField: __il::Gc<crate::System::Action_1<bool>>,
        }
        methods {
            ctor fn New();
            inst fn OnStateChanged();
            virtual(11) fn UpdateBackground();
            inst fn _ctor() = ".ctor";
            inst fn get_State() -> bool;
            inst fn get_StateChanged() -> __il::Gc<crate::System::Action_1<bool>>;
            inst fn set_State(value: bool);
            inst fn set_StateChanged(value: __il::Gc<crate::System::Action_1<bool>>);
        }
    }
}

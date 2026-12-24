use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Generic+Switch")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface.Generic", "Switch", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Generic+Switch")]
    class Switch: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ButtonWithIcon, marker = UnityObject {
        fields {
            pub _toggleIconOn: __il::Gc<crate::UnityEngine::Texture2D>,
            pub _toggleIconOff: __il::Gc<crate::UnityEngine::Texture2D>,
            pub _Tweak_k__BackingField: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::Tweak>,
            pub _StateChanged_k__BackingField: __il::Gc<crate::System::Action_1<bool>>,
        }
        methods {
            ctor fn New();
            inst fn OnStateChanged();
            inst fn SetToggleIcons(onState: __il::Gc<crate::UnityEngine::Texture2D>, offState: __il::Gc<crate::UnityEngine::Texture2D>);
            inst fn Start();
            virtual(12) fn UpdateIcon();
            inst fn _ctor() = ".ctor";
            inst fn get_State() -> bool;
            inst fn get_StateChanged() -> __il::Gc<crate::System::Action_1<bool>>;
            inst fn get_Tweak() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::Tweak>;
            inst fn set_State(value: bool);
            inst fn set_StateChanged(value: __il::Gc<crate::System::Action_1<bool>>);
            inst fn set_Tweak(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::Tweak>);
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Generic+Button")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface.Generic", "Button", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Generic+Button")]
    class Button: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::InteractableController, marker = UnityObject {
        fields {
            pub _Callback_k__BackingField: __il::Gc<crate::System::Action>,
        }
        methods {
            static fn Init();
            ctor fn New();
            virtual(9) fn OnHoverChanged();
            virtual(8) fn OnPointerClick();
            inst fn _ctor() = ".ctor";
            inst fn get_Callback() -> __il::Gc<crate::System::Action>;
            static fn get_HapticsClip() -> __il::Gc<crate::GlobalNamespace::OVRHapticsClip>;
            inst fn set_Callback(value: __il::Gc<crate::System::Action>);
        }
    }
}

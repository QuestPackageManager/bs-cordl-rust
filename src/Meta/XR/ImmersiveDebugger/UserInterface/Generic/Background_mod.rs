use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Generic+Background")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface.Generic", "Background", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Generic+Background")]
    class Background: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller, marker = UnityObject {
        fields {
            pub _image: __il::Gc<crate::UnityEngine::UI::Image>,
        }
        methods {
            ctor fn New();
            virtual(5) fn Setup(owner: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>);
            inst fn _ctor() = ".ctor";
            inst fn set_Color(value: crate::UnityEngine::Color);
            inst fn set_PixelDensityMultiplier(value: f32);
            inst fn set_RaycastTarget(value: bool);
            inst fn set_Sprite(value: __il::Gc<crate::UnityEngine::Sprite>);
        }
    }
}

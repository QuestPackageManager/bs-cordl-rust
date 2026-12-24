use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Generic+ImageStyle")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface.Generic", "ImageStyle", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Generic+ImageStyle")]
    class ImageStyle: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Style, fields_at = 0x19, marker = UnityObject {
        fields {
            pub enabled: bool,
            pub icon: __il::Gc<crate::UnityEngine::Texture2D>,
            pub sprite: __il::Gc<crate::UnityEngine::Sprite>,
            pub color: crate::UnityEngine::Color,
            pub colorHover: crate::UnityEngine::Color,
            pub colorOff: crate::UnityEngine::Color,
            pub pixelDensityMultiplier: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}

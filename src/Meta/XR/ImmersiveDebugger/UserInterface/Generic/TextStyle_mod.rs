use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Generic+TextStyle")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface.Generic", "TextStyle", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Generic+TextStyle")]
    class TextStyle: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Style, fields_at = 0x1c, marker = UnityObject {
        fields {
            pub textAlignement: crate::UnityEngine::TextAnchor,
            pub font: __il::Gc<crate::UnityEngine::Font>,
            pub fontSize: i32,
            pub color: crate::UnityEngine::Color,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}

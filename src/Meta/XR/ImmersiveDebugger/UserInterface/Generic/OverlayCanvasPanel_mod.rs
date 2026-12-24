use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Generic+OverlayCanvasPanel")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface.Generic", "OverlayCanvasPanel", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Generic+OverlayCanvasPanel")]
    class OverlayCanvasPanel: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Panel, marker = UnityObject {
        fields {
            pub _overlayCanvas: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::OverlayCanvas>,
        }
        methods {
            ctor fn New();
            virtual(5) fn Setup(owner: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>);
            inst fn _ctor() = ".ctor";
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Generic+ScrollViewport")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface.Generic", "ScrollViewport", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Generic+ScrollViewport")]
    class ScrollViewport: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller, marker = UnityObject {
        fields {
            pub _image: __il::Gc<crate::UnityEngine::UI::RawImage>,
            pub _mask: __il::Gc<crate::UnityEngine::UI::Mask>,
            pub _flex: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Flex>,
        }
        methods {
            ctor fn New();
            virtual(5) fn Setup(owner: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>);
            inst fn _ctor() = ".ctor";
            inst fn get_Flex() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Flex>;
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Generic+ScrollView")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface.Generic", "ScrollView", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Generic+ScrollView")]
    class ScrollView: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::InteractableController, marker = UnityObject {
        fields {
            pub _scrollRect: __il::Gc<crate::UnityEngine::UI::ScrollRect>,
            pub _viewport: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ScrollViewport>,
            pub _mask: __il::Gc<crate::UnityEngine::UI::Mask>,
            pub _previousProgress: f32,
        }
        methods {
            ctor fn New();
            virtual(7) fn RefreshLayoutPostChildren();
            virtual(6) fn RefreshLayoutPreChildren();
            virtual(5) fn Setup(owner: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>);
            inst fn _ctor() = ".ctor";
            inst fn get_Flex() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Flex>;
            inst fn get_Progress() -> f32;
            inst fn get_ScrollRect() -> __il::Gc<crate::UnityEngine::UI::ScrollRect>;
            inst fn set_Progress(value: f32);
        }
    }
}

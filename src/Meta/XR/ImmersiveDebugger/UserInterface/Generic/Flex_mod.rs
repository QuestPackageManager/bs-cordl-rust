use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Generic+Flex")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface.Generic", "Flex", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Generic+Flex")]
    class Flex: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller, fields_at = 0x6c, marker = UnityObject {
        fields {
            pub _sizeDelta: crate::UnityEngine::Vector2,
            pub _ScrollViewport_k__BackingField: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ScrollViewport>,
            pub _previousAnchoredPosition: crate::System::Nullable_1<crate::UnityEngine::Vector2>,
        }
        methods {
            inst fn Forget(controller: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>);
            inst fn ForgetAll();
            static fn IsVerticallyInViewport(controller: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>, viewportRect: crate::UnityEngine::Rect, scroll: crate::UnityEngine::Vector2) -> bool;
            inst fn LateUpdate();
            ctor fn New();
            virtual(7) fn RefreshLayoutPostChildren();
            virtual(6) fn RefreshLayoutPreChildren();
            inst fn RefreshVisibilities(force: bool);
            inst fn Remember(controller: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>);
            inst fn UpdateAnchoredPosition(controller: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>, offset: __il::ByRefMut<crate::UnityEngine::Vector2>, direction: crate::UnityEngine::Vector2);
            inst fn UpdateChildrenWidth();
            inst fn _ctor() = ".ctor";
            inst fn get_ScrollViewport() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ScrollViewport>;
            inst fn get_SizeDelta() -> crate::UnityEngine::Vector2;
            inst fn get_SizeDeltaWithMargin() -> crate::UnityEngine::Vector2;
            inst fn set_ScrollViewport(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ScrollViewport>);
        }
    }
}

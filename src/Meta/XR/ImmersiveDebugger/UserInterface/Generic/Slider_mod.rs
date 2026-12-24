use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Generic+Slider")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface.Generic", "Slider", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Generic+Slider")]
    class Slider: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Button, marker = UnityObject {
        implements {
            crate::UnityEngine::EventSystems::IDragHandler,
            crate::UnityEngine::EventSystems::IEventSystemHandler,
            crate::UnityEngine::EventSystems::IInitializePotentialDragHandler,
        }
        fields {
            pub _emptyBackground: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Background>,
            pub _fillBackground: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Background>,
            pub _pill: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Icon>,
            pub _Tweak_k__BackingField: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::Tweak>,
            pub _emptyBackgroundStyle: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>,
            pub _fillBackgroundStyle: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>,
        }
        methods {
            inst fn MayDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>) -> bool;
            ctor fn New();
            inst fn OnDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn OnInitializePotentialDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(5) fn Setup(owner: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>);
            inst fn Update();
            inst fn UpdatePillPosition();
            inst fn _ctor() = ".ctor";
            inst fn get_Tweak() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::Tweak>;
            inst fn set_EmptyBackgroundStyle(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>);
            inst fn set_FillBackgroundStyle(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>);
            inst fn set_Tweak(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::Tweak>);
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Generic+PointerHandler")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface.Generic", "PointerHandler", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Generic+PointerHandler")]
    class PointerHandler: crate::UnityEngine::EventSystems::UIBehaviour, marker = UnityObject {
        implements {
            crate::UnityEngine::EventSystems::IEventSystemHandler,
            crate::UnityEngine::EventSystems::IPointerClickHandler,
            crate::UnityEngine::EventSystems::IPointerEnterHandler,
            crate::UnityEngine::EventSystems::IPointerExitHandler,
        }
        fields {
            pub _Controller_k__BackingField: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::InteractableController>,
        }
        methods {
            ctor fn New();
            inst fn OnPointerClick(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn OnPointerEnter(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn OnPointerExit(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn _ctor() = ".ctor";
            inst fn get_Controller() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::InteractableController>;
            inst fn set_Controller(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::InteractableController>);
        }
    }
}

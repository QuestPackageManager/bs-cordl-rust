use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+InteractableTextMeshPro")]
cordl_type! {
    #[il2cpp("HMUI", "InteractableTextMeshPro", feature = "HMUI+InteractableTextMeshPro")]
    class InteractableTextMeshPro: crate::UnityEngine::EventSystems::UIBehaviour, marker = UnityObject {
        fields {
            pub _interactionAlpha: f32,
            pub _noInteractionAlpha: f32,
            pub _text: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _canvasGroupCache: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::CanvasGroup>>>,
        }
        methods {
            ctor fn New();
            virtual(14) fn OnCanvasGroupChanged();
            inst fn _ctor() = ".ctor";
        }
    }
}

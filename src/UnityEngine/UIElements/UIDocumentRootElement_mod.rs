use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIDocumentRootElement")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UIDocumentRootElement", feature = "UnityEngine+UIElements+UIDocumentRootElement")]
    class UIDocumentRootElement: crate::UnityEngine::UIElements::TemplateContainer {
        fields {
            pub document: __il::Gc<crate::UnityEngine::UIElements::UIDocument>,
            pub _uiRenderer_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::UIRenderer>,
        }
        methods {
            ctor fn New(document: __il::Gc<crate::UnityEngine::UIElements::UIDocument>, sourceAsset: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>);
            inst fn _ctor(document: __il::Gc<crate::UnityEngine::UIElements::UIDocument>, sourceAsset: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>) = ".ctor";
            inst fn get_uiRenderer() -> __il::Gc<crate::UnityEngine::UIElements::UIRenderer>;
            inst fn set_uiRenderer(value: __il::Gc<crate::UnityEngine::UIElements::UIRenderer>);
        }
    }
}

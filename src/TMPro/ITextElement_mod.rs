use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+ITextElement")]
cordl_type! {
    #[il2cpp("TMPro", "ITextElement", feature = "TMPro+ITextElement")]
    interface ITextElement, contract = ITextElement_Methods {
        methods {
            virtual(2) fn GetInstanceID() -> i32;
            virtual(1) fn Rebuild(update: crate::UnityEngine::UI::CanvasUpdate);
            virtual(0) fn get_sharedMaterial() -> __il::Gc<crate::UnityEngine::Material>;
        }
    }
}

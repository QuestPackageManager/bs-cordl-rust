use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+IForcedHighlightHandler")]
cordl_type! {
    #[il2cpp("HMUI", "IForcedHighlightHandler", feature = "HMUI+IForcedHighlightHandler")]
    interface IForcedHighlightHandler, contract = IForcedHighlightHandler_Methods {
        methods {
            virtual(0) fn SetForcedHighlight(forced: bool);
        }
    }
}

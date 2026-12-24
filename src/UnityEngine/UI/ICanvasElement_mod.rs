use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+ICanvasElement")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "ICanvasElement", feature = "UnityEngine+UI+ICanvasElement")]
    interface ICanvasElement, contract = ICanvasElement_Methods {
        methods {
            virtual(3) fn GraphicUpdateComplete();
            virtual(4) fn IsDestroyed() -> bool;
            virtual(2) fn LayoutComplete();
            virtual(0) fn Rebuild(executing: crate::UnityEngine::UI::CanvasUpdate);
            virtual(1) fn get_transform() -> __il::Gc<crate::UnityEngine::Transform>;
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IVisualElementChangeProcessor")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IVisualElementChangeProcessor", feature = "UnityEngine+UIElements+IVisualElementChangeProcessor")]
    interface IVisualElementChangeProcessor, contract = IVisualElementChangeProcessor_Methods {
        methods {
            virtual(0) fn BeginProcessing(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            virtual(2) fn EndProcessing(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            virtual(1) fn ProcessChanges(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>, changes: __il::Gc<crate::UnityEngine::UIElements::AuthoringChanges>);
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IRuntimePanel")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IRuntimePanel", feature = "UnityEngine+UIElements+IRuntimePanel")]
    interface IRuntimePanel, contract = IRuntimePanel_Methods {
        implements {
            crate::System::IDisposable,
            crate::UnityEngine::UIElements::IPanel,
        }
    }
}

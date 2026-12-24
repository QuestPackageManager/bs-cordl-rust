use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IGroupBox")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IGroupBox", feature = "UnityEngine+UIElements+IGroupBox")]
    interface IGroupBox, contract = IGroupBox_Methods {
        methods {
            virtual(0) fn OnOptionAdded(option: __il::Gc<crate::UnityEngine::UIElements::IGroupBoxOption>);
            virtual(1) fn OnOptionRemoved(option: __il::Gc<crate::UnityEngine::UIElements::IGroupBoxOption>);
        }
    }
}

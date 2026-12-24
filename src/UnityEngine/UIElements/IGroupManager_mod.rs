use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IGroupManager")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IGroupManager", feature = "UnityEngine+UIElements+IGroupManager")]
    interface IGroupManager, contract = IGroupManager_Methods {
        methods {
            virtual(0) fn Init(groupBox: __il::Gc<crate::UnityEngine::UIElements::IGroupBox>);
            virtual(1) fn OnOptionSelectionChanged(selectedOption: __il::Gc<crate::UnityEngine::UIElements::IGroupBoxOption>);
            virtual(2) fn RegisterOption(option: __il::Gc<crate::UnityEngine::UIElements::IGroupBoxOption>);
            virtual(3) fn UnregisterOption(option: __il::Gc<crate::UnityEngine::UIElements::IGroupBoxOption>);
        }
    }
}

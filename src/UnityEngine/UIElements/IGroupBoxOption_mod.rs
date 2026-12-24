use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IGroupBoxOption")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IGroupBoxOption", feature = "UnityEngine+UIElements+IGroupBoxOption")]
    interface IGroupBoxOption, contract = IGroupBoxOption_Methods {
        methods {
            virtual(0) fn SetSelected(selected: bool);
        }
    }
}

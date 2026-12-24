use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+Internal+IPropertyBagRegister")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "IPropertyBagRegister", feature = "Unity+Properties+Internal+IPropertyBagRegister")]
    interface IPropertyBagRegister, contract = IPropertyBagRegister_Methods {
        methods {
            virtual(0) fn Register();
        }
    }
}

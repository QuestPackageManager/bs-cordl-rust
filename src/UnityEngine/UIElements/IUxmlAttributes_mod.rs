use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IUxmlAttributes")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IUxmlAttributes", feature = "UnityEngine+UIElements+IUxmlAttributes")]
    interface IUxmlAttributes, contract = IUxmlAttributes_Methods {
        methods {
            virtual(0) fn TryGetAttributeValue(attributeName: __il::Gc<__il::Il2CppString>, value: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IBindable")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IBindable", feature = "UnityEngine+UIElements+IBindable")]
    interface IBindable, contract = IBindable_Methods {
        methods {
            virtual(0) fn get_binding() -> __il::Gc<crate::UnityEngine::UIElements::IBinding>;
            virtual(1) fn set_bindingPath(value: __il::Gc<__il::Il2CppString>);
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IBaseUxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IBaseUxmlFactory", feature = "UnityEngine+UIElements+IBaseUxmlFactory")]
    interface IBaseUxmlFactory, contract = IBaseUxmlFactory_Methods {
        methods {
            virtual(2) fn AcceptsAttributeBag(bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext) -> bool;
            virtual(0) fn get_uxmlQualifiedName() -> __il::Gc<__il::Il2CppString>;
            virtual(1) fn get_uxmlType() -> __il::Gc<crate::System::Type>;
        }
    }
}

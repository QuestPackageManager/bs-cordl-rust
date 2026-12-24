use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BaseUxmlFactory_2")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BaseUxmlFactory`2", feature = "UnityEngine+UIElements+BaseUxmlFactory_2")]
    class BaseUxmlFactory_2<TCreatedType, TTraits>: __il::Il2CppObject, contract = BaseUxmlFactory_2_Methods {
        fields {
            pub m_Traits: TTraits,
        }
        methods {
            virtual(8) fn AcceptsAttributeBag(bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_uxmlName() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn get_uxmlNamespace() -> __il::Gc<__il::Il2CppString>;
            virtual(6) fn get_uxmlQualifiedName() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_uxmlType() -> __il::Gc<crate::System::Type>;
        }
    }
}

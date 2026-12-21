use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlEnumAttributeDescription_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlEnumAttributeDescription`1", feature = "UnityEngine+UIElements+UxmlEnumAttributeDescription_1")]
    class UxmlEnumAttributeDescription_1<T>: crate::UnityEngine::UIElements::TypedUxmlAttributeDescription_1<T> {
        methods {
            static fn ConvertValueToEnum<U>(v: __il::Gc<__il::Il2CppString>, defaultValue: U) -> U;
            static fn GetEnumNameErrorMessage(v: __il::Gc<__il::Il2CppString>, enumType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppString>;
            static fn GetEnumRangeErrorMessage(v: __il::Gc<__il::Il2CppString>, enumType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppString>;
            virtual(4) fn GetValueFromBag(bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext) -> T;
            ctor fn New();
            inst fn TryGetValueFromBag(bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext, value: __il::ByRefMut<T>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}

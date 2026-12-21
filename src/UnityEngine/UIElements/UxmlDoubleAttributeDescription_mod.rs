use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlDoubleAttributeDescription")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlDoubleAttributeDescription", feature = "UnityEngine+UIElements+UxmlDoubleAttributeDescription")]
    class UxmlDoubleAttributeDescription: crate::UnityEngine::UIElements::TypedUxmlAttributeDescription_1<f64> {
        methods {
            static fn ConvertValueToDouble(v: __il::Gc<__il::Il2CppString>, defaultValue: f64) -> f64;
            virtual(4) fn GetValueFromBag(bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext) -> f64;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}

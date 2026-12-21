use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlFloatAttributeDescription")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlFloatAttributeDescription", feature = "UnityEngine+UIElements+UxmlFloatAttributeDescription")]
    class UxmlFloatAttributeDescription: crate::UnityEngine::UIElements::TypedUxmlAttributeDescription_1<f32> {
        methods {
            static fn ConvertValueToFloat(v: __il::Gc<__il::Il2CppString>, defaultValue: f32) -> f32;
            virtual(4) fn GetValueFromBag(bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext) -> f32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ICustomStyle")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ICustomStyle", feature = "UnityEngine+UIElements+ICustomStyle")]
    interface ICustomStyle, contract = ICustomStyle_Methods {
        methods {
            virtual(0) fn TryGetValue_CustomStyleProperty_1_ByRefMut0(property: crate::UnityEngine::UIElements::CustomStyleProperty_1<f32>, value: __il::ByRefMut<f32>) -> bool = "TryGetValue";
            virtual(1) fn TryGetValue_CustomStyleProperty_1_ByRefMut1(property: crate::UnityEngine::UIElements::CustomStyleProperty_1<i32>, value: __il::ByRefMut<i32>) -> bool = "TryGetValue";
            virtual(2) fn TryGetValue_CustomStyleProperty_1_ByRefMut2(property: crate::UnityEngine::UIElements::CustomStyleProperty_1<crate::UnityEngine::Color>, value: __il::ByRefMut<crate::UnityEngine::Color>) -> bool = "TryGetValue";
            virtual(3) fn TryGetValue_CustomStyleProperty_1_ByRefMut3(property: crate::UnityEngine::UIElements::CustomStyleProperty_1<__il::Gc<crate::UnityEngine::Texture2D>>, value: __il::ByRefMut<__il::Gc<crate::UnityEngine::Texture2D>>) -> bool = "TryGetValue";
            virtual(4) fn TryGetValue_CustomStyleProperty_1_ByRefMut4(property: crate::UnityEngine::UIElements::CustomStyleProperty_1<__il::Gc<crate::UnityEngine::Sprite>>, value: __il::ByRefMut<__il::Gc<crate::UnityEngine::Sprite>>) -> bool = "TryGetValue";
            virtual(5) fn TryGetValue_CustomStyleProperty_1_ByRefMut5(property: crate::UnityEngine::UIElements::CustomStyleProperty_1<__il::Gc<crate::UnityEngine::UIElements::VectorImage>>, value: __il::ByRefMut<__il::Gc<crate::UnityEngine::UIElements::VectorImage>>) -> bool = "TryGetValue";
            virtual(6) fn TryGetValue_CustomStyleProperty_1_ByRefMut6(property: crate::UnityEngine::UIElements::CustomStyleProperty_1<__il::Gc<__il::Il2CppString>>, value: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool = "TryGetValue";
        }
    }
}

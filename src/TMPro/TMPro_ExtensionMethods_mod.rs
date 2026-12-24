use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMPro_ExtensionMethods")]
cordl_type! {
    #[il2cpp("TMPro", "TMPro_ExtensionMethods", feature = "TMPro+TMPro_ExtensionMethods")]
    class TMPro_ExtensionMethods: __il::Il2CppObject {
        methods {
            static fn ArrayToString(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> __il::Gc<__il::Il2CppString>;
            static fn CompareRGB_Color32_Color32_0(a: crate::UnityEngine::Color32, b: crate::UnityEngine::Color32) -> bool = "CompareRGB";
            static fn CompareRGB_Color_Color1(a: crate::UnityEngine::Color, b: crate::UnityEngine::Color) -> bool = "CompareRGB";
            static fn Compare_Color32_Color32_0(a: crate::UnityEngine::Color32, b: crate::UnityEngine::Color32) -> bool = "Compare";
            static fn Compare_Color_Color1(a: crate::UnityEngine::Color, b: crate::UnityEngine::Color) -> bool = "Compare";
            static fn Compare_Quaternion_Quaternion_i32_3(q1: crate::UnityEngine::Quaternion, q2: crate::UnityEngine::Quaternion, accuracy: i32) -> bool = "Compare";
            static fn Compare_Vector3_Vector3_i32_2(v1: crate::UnityEngine::Vector3, v2: crate::UnityEngine::Vector3, accuracy: i32) -> bool = "Compare";
            static fn FindInstanceID<T>(list: __il::Gc<crate::System::Collections::Generic::List_1<T>>, target: T) -> i32;
            static fn GammaToLinear_Color32_0(c: crate::UnityEngine::Color32) -> crate::UnityEngine::Color32 = "GammaToLinear";
            static fn GammaToLinear_u8_1(value: u8) -> u8 = "GammaToLinear";
            static fn IntToString_Il2CppArray0(unicodes: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<__il::Il2CppString> = "IntToString";
            static fn IntToString_i32_i32_1(unicodes: __il::Gc<__il::Il2CppArray<i32>>, start: i32, length: i32) -> __il::Gc<__il::Il2CppString> = "IntToString";
            static fn MinAlpha(c1: crate::UnityEngine::Color, c2: crate::UnityEngine::Color) -> crate::UnityEngine::Color;
            static fn Multiply(c1: crate::UnityEngine::Color32, c2: crate::UnityEngine::Color32) -> crate::UnityEngine::Color32;
            static fn TagToInt(s: __il::Gc<__il::Il2CppString>) -> i32;
            static fn Tint_Color32_0(c1: crate::UnityEngine::Color32, c2: crate::UnityEngine::Color32) -> crate::UnityEngine::Color32 = "Tint";
            static fn Tint_f32_1(c1: crate::UnityEngine::Color32, tint: f32) -> crate::UnityEngine::Color32 = "Tint";
            static fn ToIntArray(text: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<i32>>;
            static fn UintToString(unicodes: __il::Gc<crate::System::Collections::Generic::List_1<u32>>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}

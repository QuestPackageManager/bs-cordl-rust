use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+PreferenceDictionary")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "PreferenceDictionary", feature = "UnityEngine+ProBuilder+PreferenceDictionary")]
    class PreferenceDictionary: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        implements {
            crate::UnityEngine::ISerializationCallbackReceiver,
            crate::UnityEngine::ProBuilder::IHasDefault,
        }
        fields {
            pub m_Bool: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, bool>>,
            pub m_Int: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, i32>>,
            pub m_Float: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, f32>>,
            pub m_String: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>,
            pub m_Color: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, crate::UnityEngine::Color>>,
            pub m_Material: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::UnityEngine::Material>>>,
            pub m_Bool_keys: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub m_Int_keys: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub m_Float_keys: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub m_String_keys: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub m_Color_keys: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub m_Material_keys: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub m_Bool_values: __il::Gc<crate::System::Collections::Generic::List_1<bool>>,
            pub m_Int_values: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub m_Float_values: __il::Gc<crate::System::Collections::Generic::List_1<f32>>,
            pub m_String_values: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub m_Color_values: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Color>>,
            pub m_Material_values: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Material>>>,
        }
        methods {
            inst fn Clear();
            inst fn DeleteKey(key: __il::Gc<__il::Il2CppString>);
            inst fn Get<T>(key: __il::Gc<__il::Il2CppString>, fallback: T) -> T;
            inst fn GetBool(key: __il::Gc<__il::Il2CppString>, fallback: bool) -> bool;
            inst fn GetBoolDictionary() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, bool>>;
            inst fn GetColor(key: __il::Gc<__il::Il2CppString>, fallback: crate::UnityEngine::Color) -> crate::UnityEngine::Color;
            inst fn GetColorDictionary() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, crate::UnityEngine::Color>>;
            inst fn GetFloat(key: __il::Gc<__il::Il2CppString>, fallback: f32) -> f32;
            inst fn GetFloatDictionary() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, f32>>;
            inst fn GetInt(key: __il::Gc<__il::Il2CppString>, fallback: i32) -> i32;
            inst fn GetIntDictionary() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, i32>>;
            inst fn GetMaterial(key: __il::Gc<__il::Il2CppString>, fallback: __il::Gc<crate::UnityEngine::Material>) -> __il::Gc<crate::UnityEngine::Material>;
            inst fn GetMaterialDictionary() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::UnityEngine::Material>>>;
            inst fn GetString(key: __il::Gc<__il::Il2CppString>, fallback: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetStringDictionary() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>;
            inst fn HasKey_Il2CppString0(key: __il::Gc<__il::Il2CppString>) -> bool = "HasKey";
            inst fn HasKey_Il2CppString1<T>(key: __il::Gc<__il::Il2CppString>) -> bool = "HasKey";
            ctor fn New();
            inst fn OnAfterDeserialize();
            inst fn OnBeforeSerialize();
            inst fn Set<T>(key: __il::Gc<__il::Il2CppString>, value: T);
            inst fn SetBool(key: __il::Gc<__il::Il2CppString>, value: bool);
            inst fn SetColor(key: __il::Gc<__il::Il2CppString>, value: crate::UnityEngine::Color);
            inst fn SetDefaultValues();
            inst fn SetFloat(key: __il::Gc<__il::Il2CppString>, value: f32);
            inst fn SetInt(key: __il::Gc<__il::Il2CppString>, value: i32);
            inst fn SetMaterial(key: __il::Gc<__il::Il2CppString>, value: __il::Gc<crate::UnityEngine::Material>);
            inst fn SetString(key: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
        }
    }
}

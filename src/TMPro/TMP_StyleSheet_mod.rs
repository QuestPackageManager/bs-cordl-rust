use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_StyleSheet")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_StyleSheet", feature = "TMPro+TMP_StyleSheet")]
    class TMP_StyleSheet: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub m_StyleList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_Style>>>,
            pub m_StyleLookupDictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::TMPro::TMP_Style>>>,
        }
        methods {
            inst fn GetStyle_Il2CppString1(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::TMPro::TMP_Style> = "GetStyle";
            inst fn GetStyle_i32_0(hashCode: i32) -> __il::Gc<crate::TMPro::TMP_Style> = "GetStyle";
            inst fn LoadStyleDictionaryInternal();
            ctor fn New();
            inst fn RefreshStyles();
            inst fn Reset();
            inst fn _ctor() = ".ctor";
            inst fn get_styles() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_Style>>>;
        }
    }
}

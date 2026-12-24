use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_LinkInfo")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_LinkInfo", feature = "TMPro+TMP_LinkInfo")]
    struct TMP_LinkInfo {
        fields {
            pub textComponent: __il::Gc<crate::TMPro::TMP_Text>,
            pub hashCode: i32,
            pub linkIdFirstCharacterIndex: i32,
            pub linkIdLength: i32,
            pub linkTextfirstCharacterIndex: i32,
            pub linkTextLength: i32,
            pub linkID: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
        }
        methods {
            inst fn GetLink() -> __il::Gc<__il::Il2CppString>;
            inst fn GetLinkID() -> __il::Gc<__il::Il2CppString>;
            inst fn GetLinkText() -> __il::Gc<__il::Il2CppString>;
            inst fn SetLinkID(text: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, startIndex: i32, length: i32);
        }
    }
}

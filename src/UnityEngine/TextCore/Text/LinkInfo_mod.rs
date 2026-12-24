use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+LinkInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "LinkInfo", feature = "UnityEngine+TextCore+Text+LinkInfo")]
    struct LinkInfo {
        fields {
            pub hashCode: i32,
            pub linkIdFirstCharacterIndex: i32,
            pub linkIdLength: i32,
            pub linkTextfirstCharacterIndex: i32,
            pub linkTextLength: i32,
            pub linkId: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub m_LinkIdString: __il::Gc<__il::Il2CppString>,
            pub m_LinkTextString: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn GetLinkId() -> __il::Gc<__il::Il2CppString>;
            inst fn GetLinkText(textInfo: __il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>) -> __il::Gc<__il::Il2CppString>;
            inst fn SetLinkId(text: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, startIndex: i32, length: i32);
        }
    }
}

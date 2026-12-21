use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+FaceInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore", "FaceInfo", feature = "UnityEngine+TextCore+FaceInfo")]
    struct FaceInfo {
        fields {
            pub m_FaceIndex: i32,
            pub m_FamilyName: __il::Gc<__il::Il2CppString>,
            pub m_StyleName: __il::Gc<__il::Il2CppString>,
            pub m_PointSize: f32,
            pub m_Scale: f32,
            pub m_UnitsPerEM: i32,
            pub m_LineHeight: f32,
            pub m_AscentLine: f32,
            pub m_CapLine: f32,
            pub m_MeanLine: f32,
            pub m_Baseline: f32,
            pub m_DescentLine: f32,
            pub m_SuperscriptOffset: f32,
            pub m_SuperscriptSize: f32,
            pub m_SubscriptOffset: f32,
            pub m_SubscriptSize: f32,
            pub m_UnderlineOffset: f32,
            pub m_UnderlineThickness: f32,
            pub m_StrikethroughOffset: f32,
            pub m_StrikethroughThickness: f32,
            pub m_TabWidth: f32,
        }
        methods {
            inst fn get_ascentLine() -> f32;
            inst fn get_baseline() -> f32;
            inst fn get_capLine() -> f32;
            inst fn get_descentLine() -> f32;
            inst fn get_faceIndex() -> i32;
            inst fn get_familyName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_lineHeight() -> f32;
            inst fn get_meanLine() -> f32;
            inst fn get_pointSize() -> f32;
            inst fn get_scale() -> f32;
            inst fn get_strikethroughOffset() -> f32;
            inst fn get_styleName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_subscriptOffset() -> f32;
            inst fn get_subscriptSize() -> f32;
            inst fn get_superscriptOffset() -> f32;
            inst fn get_superscriptSize() -> f32;
            inst fn get_tabWidth() -> f32;
            inst fn get_underlineOffset() -> f32;
            inst fn get_underlineThickness() -> f32;
            inst fn get_unitsPerEM() -> i32;
            inst fn set_capLine(value: f32);
            inst fn set_meanLine(value: f32);
            inst fn set_scale(value: f32);
            inst fn set_strikethroughOffset(value: f32);
            inst fn set_unitsPerEM(value: i32);
        }
    }
}

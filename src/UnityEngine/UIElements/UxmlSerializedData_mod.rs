use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlSerializedData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlSerializedData", feature = "UnityEngine+UIElements+UxmlSerializedData")]
    class UxmlSerializedData: __il::Il2CppObject, contract = UxmlSerializedData_Methods {
        fields {
            pub uxmlAssetId: i32,
        }
        consts {
            AttributeFlagSuffix: &'static str = "_UxmlAttributeFlags";
            k_DefaultFlags: crate::UnityEngine::UIElements::UxmlSerializedData_UxmlAttributeFlags = <crate::UnityEngine::UIElements::UxmlSerializedData_UxmlAttributeFlags>::OverriddenInUxml;
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+UxmlSerializedData+UxmlAttributeFlags")]
            pub UxmlAttributeFlags = crate::UnityEngine::UIElements::UxmlSerializedData_UxmlAttributeFlags;
        }
        methods {
            abstract(4) fn CreateInstance() -> __il::Gc<__il::Il2CppObject>;
            abstract(5) fn Deserialize(obj: __il::Gc<__il::Il2CppObject>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UxmlSerializedData+UxmlAttributeFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UxmlSerializedData/UxmlAttributeFlags")]
    enum UxmlSerializedData_UxmlAttributeFlags: u8 {
        Ignore = 0u8,
        OverriddenInUxml = 1u8,
        DefaultValue = 2u8,
    }
}

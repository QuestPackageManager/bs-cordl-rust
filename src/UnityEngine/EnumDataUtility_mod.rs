use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EnumDataUtility")]
cordl_type! {
    #[il2cpp("UnityEngine", "EnumDataUtility", feature = "UnityEngine+EnumDataUtility")]
    class EnumDataUtility: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+EnumDataUtility+CachedType")]
            pub CachedType = crate::UnityEngine::EnumDataUtility_CachedType;
        }
        methods {
            static fn CheckObsoleteAddition(field: __il::Gc<crate::System::Reflection::FieldInfo>, cachedType: crate::UnityEngine::EnumDataUtility_CachedType) -> bool;
            static fn EnumNameFromEnumField(field: __il::Gc<crate::System::Reflection::FieldInfo>, nicifyName: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>) -> __il::Gc<__il::Il2CppString>;
            static fn EnumTooltipFromEnumField(field: __il::Gc<crate::System::Reflection::FieldInfo>) -> __il::Gc<__il::Il2CppString>;
            static fn GetCachedEnumData(enumType: __il::Gc<crate::System::Type>, cachedType: crate::UnityEngine::EnumDataUtility_CachedType, nicifyName: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>) -> crate::UnityEngine::EnumData;
            static fn HandleInspectorOrderAttribute(enumType: __il::Gc<crate::System::Type>, enumData: __il::ByRefMut<crate::UnityEngine::EnumData>);
            static fn _EnumNameFromEnumField_g__NicifyName_8_0(arg0: __il::ByRefMut<__il::ValueTypePadding<16>>) -> __il::Gc<__il::Il2CppString> = "<EnumNameFromEnumField>g__NicifyName|8_0";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+EnumDataUtility+CachedType")]
cordl_type! {
    #[il2cpp("UnityEngine", "EnumDataUtility/CachedType")]
    enum EnumDataUtility_CachedType: i32 {
        ExcludeObsolete = 0i32,
        IncludeAllObsolete = 2i32,
        IncludeObsoleteExceptErrors = 1i32,
    }
}

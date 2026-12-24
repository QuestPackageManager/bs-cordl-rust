use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+EnumUtils")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "EnumUtils", feature = "Newtonsoft+Json+Utilities+EnumUtils")]
    class EnumUtils: __il::Il2CppObject {
        consts {
            EnumSeparatorChar: __il::Il2CppChar = __il::Il2CppChar(',' as u16);
            EnumSeparatorString: &'static str = ", ";
        }
        methods {
            static fn FindIndexByName(enumNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, value: __il::Gc<__il::Il2CppString>, valueIndex: i32, valueSubstringLength: i32, comparison: crate::System::StringComparison) -> crate::System::Nullable_1<i32>;
            static fn GetEnumValuesAndNames(enumType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Newtonsoft::Json::Utilities::EnumInfo>;
            static fn GetFlagsValues<T>(value: T) -> __il::Gc<crate::System::Collections::Generic::IList_1<T>>;
            static fn InitializeValuesAndNames(key: crate::Newtonsoft::Json::Utilities::StructMultiKey_2<__il::Gc<crate::System::Type>, __il::Gc<crate::Newtonsoft::Json::Serialization::NamingStrategy>>) -> __il::Gc<crate::Newtonsoft::Json::Utilities::EnumInfo>;
            static fn InternalFlagsFormat(entry: __il::Gc<crate::Newtonsoft::Json::Utilities::EnumInfo>, result: u64) -> __il::Gc<__il::Il2CppString>;
            static fn MatchName(value: __il::Gc<__il::Il2CppString>, enumNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, resolvedNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, valueIndex: i32, valueSubstringLength: i32, comparison: crate::System::StringComparison) -> crate::System::Nullable_1<i32>;
            static fn ParseEnum(enumType: __il::Gc<crate::System::Type>, namingStrategy: __il::Gc<crate::Newtonsoft::Json::Serialization::NamingStrategy>, value: __il::Gc<__il::Il2CppString>, disallowNumber: bool) -> __il::Gc<__il::Il2CppObject>;
            static fn ToUInt64(value: __il::Gc<__il::Il2CppObject>) -> u64;
            static fn TryToString_NamingStrategy1(enumType: __il::Gc<crate::System::Type>, value: __il::Gc<__il::Il2CppObject>, namingStrategy: __il::Gc<crate::Newtonsoft::Json::Serialization::NamingStrategy>, name: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool = "TryToString";
            static fn TryToString__cordl_bool0(enumType: __il::Gc<crate::System::Type>, value: __il::Gc<__il::Il2CppObject>, camelCase: bool, name: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool = "TryToString";
        }
    }
}

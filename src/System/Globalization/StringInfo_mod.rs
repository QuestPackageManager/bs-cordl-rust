use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+StringInfo")]
cordl_type! {
    #[il2cpp("System.Globalization", "StringInfo", feature = "System+Globalization+StringInfo")]
    class StringInfo: __il::Il2CppObject {
        fields {
            pub m_str: __il::Gc<__il::Il2CppString>,
            pub m_indexes: __il::Gc<__il::Il2CppArray<i32>>,
        }
        methods {
            virtual(0) fn Equals(value: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn GetCurrentTextElementLen(str: __il::Gc<__il::Il2CppString>, index: i32, len: i32, ucCurrent: __il::ByRefMut<crate::System::Globalization::UnicodeCategory>, currentCharCount: __il::ByRefMut<i32>) -> i32;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_0();
            ctor fn New_Il2CppString1(value: __il::Gc<__il::Il2CppString>);
            inst fn OnDeserialized(ctx: crate::System::Runtime::Serialization::StreamingContext);
            inst fn OnDeserializing(ctx: crate::System::Runtime::Serialization::StreamingContext);
            static fn ParseCombiningCharacters(str: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(value: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Indexes() -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn get_LengthInTextElements() -> i32;
            inst fn get_String() -> __il::Gc<__il::Il2CppString>;
            inst fn set_String(value: __il::Gc<__il::Il2CppString>);
        }
    }
}

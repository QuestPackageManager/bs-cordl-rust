use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+Headers+NameValueHeaderValue")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "NameValueHeaderValue", feature = "System+Net+Http+Headers+NameValueHeaderValue")]
    class NameValueHeaderValue: __il::Il2CppObject {
        implements {
            crate::System::ICloneable,
        }
        fields {
            pub value: __il::Gc<__il::Il2CppString>,
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            static fn Create(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Net::Http::Headers::NameValueHeaderValue>;
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_2();
            ctor fn New_Il2CppString_Il2CppString0(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>);
            ctor fn New_NameValueHeaderValue1(source: __il::Gc<crate::System::Net::Http::Headers::NameValueHeaderValue>);
            inst fn System_ICloneable_Clone() -> __il::Gc<__il::Il2CppObject> = "System.ICloneable.Clone";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn TryParseElement(lexer: __il::Gc<crate::System::Net::Http::Headers::Lexer>, parsedValue: __il::ByRefMut<__il::Gc<crate::System::Net::Http::Headers::NameValueHeaderValue>>, t: __il::ByRefMut<crate::System::Net::Http::Headers::Token>) -> bool;
            static fn TryParseParameters(lexer: __il::Gc<crate::System::Net::Http::Headers::Lexer>, result: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Net::Http::Headers::NameValueHeaderValue>>>>, t: __il::ByRefMut<crate::System::Net::Http::Headers::Token>) -> bool;
            static fn TryParsePragma(input: __il::Gc<__il::Il2CppString>, minimalCount: i32, result: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Net::Http::Headers::NameValueHeaderValue>>>>) -> bool;
            inst fn _ctor_2() = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString0(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_NameValueHeaderValue1(source: __il::Gc<crate::System::Net::Http::Headers::NameValueHeaderValue>) = ".ctor";
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Value() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Name(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Value(value: __il::Gc<__il::Il2CppString>);
        }
    }
}

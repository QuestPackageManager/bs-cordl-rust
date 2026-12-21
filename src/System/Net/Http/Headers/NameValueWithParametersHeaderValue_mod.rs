use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+Headers+NameValueWithParametersHeaderValue")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "NameValueWithParametersHeaderValue", feature = "System+Net+Http+Headers+NameValueWithParametersHeaderValue")]
    class NameValueWithParametersHeaderValue: crate::System::Net::Http::Headers::NameValueHeaderValue {
        implements {
            crate::System::ICloneable,
        }
        fields {
            pub parameters: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Net::Http::Headers::NameValueHeaderValue>>>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_1();
            ctor fn New_NameValueWithParametersHeaderValue0(source: __il::Gc<crate::System::Net::Http::Headers::NameValueWithParametersHeaderValue>);
            inst fn System_ICloneable_Clone() -> __il::Gc<__il::Il2CppObject> = "System.ICloneable.Clone";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn TryParse(input: __il::Gc<__il::Il2CppString>, minimalCount: i32, result: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Net::Http::Headers::NameValueWithParametersHeaderValue>>>>) -> bool;
            static fn TryParseElement(lexer: __il::Gc<crate::System::Net::Http::Headers::Lexer>, parsedValue: __il::ByRefMut<__il::Gc<crate::System::Net::Http::Headers::NameValueWithParametersHeaderValue>>, t: __il::ByRefMut<crate::System::Net::Http::Headers::Token>) -> bool;
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_NameValueWithParametersHeaderValue0(source: __il::Gc<crate::System::Net::Http::Headers::NameValueWithParametersHeaderValue>) = ".ctor";
            inst fn get_Parameters() -> __il::Gc<crate::System::Collections::Generic::ICollection_1<__il::Gc<crate::System::Net::Http::Headers::NameValueHeaderValue>>>;
        }
    }
}

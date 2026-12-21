use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+Headers+MediaTypeHeaderValue")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "MediaTypeHeaderValue", feature = "System+Net+Http+Headers+MediaTypeHeaderValue")]
    class MediaTypeHeaderValue: __il::Il2CppObject {
        implements {
            crate::System::ICloneable,
        }
        fields {
            pub parameters: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Net::Http::Headers::NameValueHeaderValue>>>,
            pub media_type: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_2();
            ctor fn New_Il2CppString0(mediaType: __il::Gc<__il::Il2CppString>);
            ctor fn New_MediaTypeHeaderValue1(source: __il::Gc<crate::System::Net::Http::Headers::MediaTypeHeaderValue>);
            static fn Parse(input: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Net::Http::Headers::MediaTypeHeaderValue>;
            inst fn System_ICloneable_Clone() -> __il::Gc<__il::Il2CppObject> = "System.ICloneable.Clone";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn TryParse(input: __il::Gc<__il::Il2CppString>, parsedValue: __il::ByRefMut<__il::Gc<crate::System::Net::Http::Headers::MediaTypeHeaderValue>>) -> bool;
            static fn TryParseMediaType(lexer: __il::Gc<crate::System::Net::Http::Headers::Lexer>, media: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> crate::System::Nullable_1<crate::System::Net::Http::Headers::Token>;
            inst fn _ctor_2() = ".ctor";
            inst fn _ctor_Il2CppString0(mediaType: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_MediaTypeHeaderValue1(source: __il::Gc<crate::System::Net::Http::Headers::MediaTypeHeaderValue>) = ".ctor";
            inst fn get_CharSet() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Parameters() -> __il::Gc<crate::System::Collections::Generic::ICollection_1<__il::Gc<crate::System::Net::Http::Headers::NameValueHeaderValue>>>;
            inst fn set_CharSet(value: __il::Gc<__il::Il2CppString>);
            inst fn set_MediaType(value: __il::Gc<__il::Il2CppString>);
        }
    }
}

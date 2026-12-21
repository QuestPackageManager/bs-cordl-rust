use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+Headers+WarningHeaderValue")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "WarningHeaderValue", feature = "System+Net+Http+Headers+WarningHeaderValue")]
    class WarningHeaderValue: __il::Il2CppObject {
        implements {
            crate::System::ICloneable,
        }
        fields {
            pub _Agent_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Code_k__BackingField: i32,
            pub _Date_k__BackingField: crate::System::Nullable_1<crate::System::DateTimeOffset>,
            pub _Text_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            static fn IsCodeValid(code: i32) -> bool;
            ctor fn New();
            inst fn System_ICloneable_Clone() -> __il::Gc<__il::Il2CppObject> = "System.ICloneable.Clone";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn TryParse(input: __il::Gc<__il::Il2CppString>, minimalCount: i32, result: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Net::Http::Headers::WarningHeaderValue>>>>) -> bool;
            static fn TryParseElement(lexer: __il::Gc<crate::System::Net::Http::Headers::Lexer>, parsedValue: __il::ByRefMut<__il::Gc<crate::System::Net::Http::Headers::WarningHeaderValue>>, t: __il::ByRefMut<crate::System::Net::Http::Headers::Token>) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_Agent() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Code() -> i32;
            inst fn get_Date() -> crate::System::Nullable_1<crate::System::DateTimeOffset>;
            inst fn get_Text() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Agent(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Code(value: i32);
            inst fn set_Date(value: crate::System::Nullable_1<crate::System::DateTimeOffset>);
            inst fn set_Text(value: __il::Gc<__il::Il2CppString>);
        }
    }
}

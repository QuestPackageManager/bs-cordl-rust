use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+Headers+AuthenticationHeaderValue")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "AuthenticationHeaderValue", feature = "System+Net+Http+Headers+AuthenticationHeaderValue")]
    class AuthenticationHeaderValue: __il::Il2CppObject {
        implements {
            crate::System::ICloneable,
        }
        fields {
            pub _Parameter_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Scheme_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_1();
            ctor fn New_Il2CppString_Il2CppString0(scheme: __il::Gc<__il::Il2CppString>, parameter: __il::Gc<__il::Il2CppString>);
            inst fn System_ICloneable_Clone() -> __il::Gc<__il::Il2CppObject> = "System.ICloneable.Clone";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn TryParseElement(lexer: __il::Gc<crate::System::Net::Http::Headers::Lexer>, parsedValue: __il::ByRefMut<__il::Gc<crate::System::Net::Http::Headers::AuthenticationHeaderValue>>, t: __il::ByRefMut<crate::System::Net::Http::Headers::Token>) -> bool;
            static fn TryParse_ByRefMut0(input: __il::Gc<__il::Il2CppString>, parsedValue: __il::ByRefMut<__il::Gc<crate::System::Net::Http::Headers::AuthenticationHeaderValue>>) -> bool = "TryParse";
            static fn TryParse_i32_ByRefMut1(input: __il::Gc<__il::Il2CppString>, minimalCount: i32, result: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Net::Http::Headers::AuthenticationHeaderValue>>>>) -> bool = "TryParse";
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString0(scheme: __il::Gc<__il::Il2CppString>, parameter: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Parameter() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Scheme() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Parameter(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Scheme(value: __il::Gc<__il::Il2CppString>);
        }
    }
}

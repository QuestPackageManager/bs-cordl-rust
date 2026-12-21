use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+Headers+StringWithQualityHeaderValue")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "StringWithQualityHeaderValue", feature = "System+Net+Http+Headers+StringWithQualityHeaderValue")]
    class StringWithQualityHeaderValue: __il::Il2CppObject {
        implements {
            crate::System::ICloneable,
        }
        fields {
            pub _Quality_k__BackingField: crate::System::Nullable_1<f64>,
            pub _Value_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New();
            inst fn System_ICloneable_Clone() -> __il::Gc<__il::Il2CppObject> = "System.ICloneable.Clone";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn TryParse(input: __il::Gc<__il::Il2CppString>, minimalCount: i32, result: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Net::Http::Headers::StringWithQualityHeaderValue>>>>) -> bool;
            static fn TryParseElement(lexer: __il::Gc<crate::System::Net::Http::Headers::Lexer>, parsedValue: __il::ByRefMut<__il::Gc<crate::System::Net::Http::Headers::StringWithQualityHeaderValue>>, t: __il::ByRefMut<crate::System::Net::Http::Headers::Token>) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_Quality() -> crate::System::Nullable_1<f64>;
            inst fn get_Value() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Quality(value: crate::System::Nullable_1<f64>);
            inst fn set_Value(value: __il::Gc<__il::Il2CppString>);
        }
    }
}

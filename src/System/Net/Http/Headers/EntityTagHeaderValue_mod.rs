use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+Headers+EntityTagHeaderValue")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "EntityTagHeaderValue", feature = "System+Net+Http+Headers+EntityTagHeaderValue")]
    class EntityTagHeaderValue: __il::Il2CppObject {
        implements {
            crate::System::ICloneable,
        }
        fields {
            pub _IsWeak_k__BackingField: bool,
            pub _Tag_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New();
            inst fn System_ICloneable_Clone() -> __il::Gc<__il::Il2CppObject> = "System.ICloneable.Clone";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn TryParseElement(lexer: __il::Gc<crate::System::Net::Http::Headers::Lexer>, parsedValue: __il::ByRefMut<__il::Gc<crate::System::Net::Http::Headers::EntityTagHeaderValue>>, t: __il::ByRefMut<crate::System::Net::Http::Headers::Token>) -> bool;
            static fn TryParse_ByRefMut0(input: __il::Gc<__il::Il2CppString>, parsedValue: __il::ByRefMut<__il::Gc<crate::System::Net::Http::Headers::EntityTagHeaderValue>>) -> bool = "TryParse";
            static fn TryParse_i32_ByRefMut1(input: __il::Gc<__il::Il2CppString>, minimalCount: i32, result: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Net::Http::Headers::EntityTagHeaderValue>>>>) -> bool = "TryParse";
            inst fn _ctor() = ".ctor";
            inst fn get_IsWeak() -> bool;
            inst fn get_Tag() -> __il::Gc<__il::Il2CppString>;
            inst fn set_IsWeak(value: bool);
            inst fn set_Tag(value: __il::Gc<__il::Il2CppString>);
        }
    }
}

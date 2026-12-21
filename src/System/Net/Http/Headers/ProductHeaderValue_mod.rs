use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+Headers+ProductHeaderValue")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "ProductHeaderValue", feature = "System+Net+Http+Headers+ProductHeaderValue")]
    class ProductHeaderValue: __il::Il2CppObject {
        implements {
            crate::System::ICloneable,
        }
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Version_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New();
            inst fn System_ICloneable_Clone() -> __il::Gc<__il::Il2CppObject> = "System.ICloneable.Clone";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn TryParse(input: __il::Gc<__il::Il2CppString>, minimalCount: i32, result: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Net::Http::Headers::ProductHeaderValue>>>>) -> bool;
            static fn TryParseElement(lexer: __il::Gc<crate::System::Net::Http::Headers::Lexer>, parsedValue: __il::ByRefMut<__il::Gc<crate::System::Net::Http::Headers::ProductHeaderValue>>, t: __il::ByRefMut<crate::System::Net::Http::Headers::Token>) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Version() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Name(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Version(value: __il::Gc<__il::Il2CppString>);
        }
    }
}

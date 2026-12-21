use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+Headers+ProductInfoHeaderValue")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "ProductInfoHeaderValue", feature = "System+Net+Http+Headers+ProductInfoHeaderValue")]
    class ProductInfoHeaderValue: __il::Il2CppObject {
        implements {
            crate::System::ICloneable,
        }
        fields {
            pub _Comment_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Product_k__BackingField: __il::Gc<crate::System::Net::Http::Headers::ProductHeaderValue>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_1();
            ctor fn New_ProductHeaderValue0(product: __il::Gc<crate::System::Net::Http::Headers::ProductHeaderValue>);
            inst fn System_ICloneable_Clone() -> __il::Gc<__il::Il2CppObject> = "System.ICloneable.Clone";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn TryParse(input: __il::Gc<__il::Il2CppString>, minimalCount: i32, result: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Net::Http::Headers::ProductInfoHeaderValue>>>>) -> bool;
            static fn TryParseElement(lexer: __il::Gc<crate::System::Net::Http::Headers::Lexer>, parsedValue: __il::ByRefMut<__il::Gc<crate::System::Net::Http::Headers::ProductInfoHeaderValue>>) -> bool;
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_ProductHeaderValue0(product: __il::Gc<crate::System::Net::Http::Headers::ProductHeaderValue>) = ".ctor";
            inst fn get_Comment() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Product() -> __il::Gc<crate::System::Net::Http::Headers::ProductHeaderValue>;
            inst fn set_Comment(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Product(value: __il::Gc<crate::System::Net::Http::Headers::ProductHeaderValue>);
        }
    }
}

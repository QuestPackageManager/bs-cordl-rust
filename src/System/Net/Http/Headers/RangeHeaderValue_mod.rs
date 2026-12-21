use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+Headers+RangeHeaderValue")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "RangeHeaderValue", feature = "System+Net+Http+Headers+RangeHeaderValue")]
    class RangeHeaderValue: __il::Il2CppObject {
        implements {
            crate::System::ICloneable,
        }
        fields {
            pub ranges: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Net::Http::Headers::RangeItemHeaderValue>>>,
            pub unit: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_0();
            ctor fn New_RangeHeaderValue1(source: __il::Gc<crate::System::Net::Http::Headers::RangeHeaderValue>);
            inst fn System_ICloneable_Clone() -> __il::Gc<__il::Il2CppObject> = "System.ICloneable.Clone";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn TryParse(input: __il::Gc<__il::Il2CppString>, parsedValue: __il::ByRefMut<__il::Gc<crate::System::Net::Http::Headers::RangeHeaderValue>>) -> bool;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_RangeHeaderValue1(source: __il::Gc<crate::System::Net::Http::Headers::RangeHeaderValue>) = ".ctor";
            inst fn get_Ranges() -> __il::Gc<crate::System::Collections::Generic::ICollection_1<__il::Gc<crate::System::Net::Http::Headers::RangeItemHeaderValue>>>;
            inst fn get_Unit() -> __il::Gc<__il::Il2CppString>;
        }
    }
}

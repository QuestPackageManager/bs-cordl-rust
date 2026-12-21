use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+Headers+ContentRangeHeaderValue")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "ContentRangeHeaderValue", feature = "System+Net+Http+Headers+ContentRangeHeaderValue")]
    class ContentRangeHeaderValue: __il::Il2CppObject {
        implements {
            crate::System::ICloneable,
        }
        fields {
            pub unit: __il::Gc<__il::Il2CppString>,
            pub _From_k__BackingField: crate::System::Nullable_1<i64>,
            pub _Length_k__BackingField: crate::System::Nullable_1<i64>,
            pub _To_k__BackingField: crate::System::Nullable_1<i64>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New();
            inst fn System_ICloneable_Clone() -> __il::Gc<__il::Il2CppObject> = "System.ICloneable.Clone";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn TryParse(input: __il::Gc<__il::Il2CppString>, parsedValue: __il::ByRefMut<__il::Gc<crate::System::Net::Http::Headers::ContentRangeHeaderValue>>) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_From() -> crate::System::Nullable_1<i64>;
            inst fn get_Length() -> crate::System::Nullable_1<i64>;
            inst fn get_To() -> crate::System::Nullable_1<i64>;
            inst fn get_Unit() -> __il::Gc<__il::Il2CppString>;
            inst fn set_From(value: crate::System::Nullable_1<i64>);
            inst fn set_Length(value: crate::System::Nullable_1<i64>);
            inst fn set_To(value: crate::System::Nullable_1<i64>);
        }
    }
}

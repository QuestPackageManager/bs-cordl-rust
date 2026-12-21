use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+Headers+RangeConditionHeaderValue")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "RangeConditionHeaderValue", feature = "System+Net+Http+Headers+RangeConditionHeaderValue")]
    class RangeConditionHeaderValue: __il::Il2CppObject {
        implements {
            crate::System::ICloneable,
        }
        fields {
            pub _Date_k__BackingField: crate::System::Nullable_1<crate::System::DateTimeOffset>,
            pub _EntityTag_k__BackingField: __il::Gc<crate::System::Net::Http::Headers::EntityTagHeaderValue>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_DateTimeOffset0(date: crate::System::DateTimeOffset);
            ctor fn New_EntityTagHeaderValue1(entityTag: __il::Gc<crate::System::Net::Http::Headers::EntityTagHeaderValue>);
            inst fn System_ICloneable_Clone() -> __il::Gc<__il::Il2CppObject> = "System.ICloneable.Clone";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn TryParse(input: __il::Gc<__il::Il2CppString>, parsedValue: __il::ByRefMut<__il::Gc<crate::System::Net::Http::Headers::RangeConditionHeaderValue>>) -> bool;
            inst fn _ctor_DateTimeOffset0(date: crate::System::DateTimeOffset) = ".ctor";
            inst fn _ctor_EntityTagHeaderValue1(entityTag: __il::Gc<crate::System::Net::Http::Headers::EntityTagHeaderValue>) = ".ctor";
            inst fn get_Date() -> crate::System::Nullable_1<crate::System::DateTimeOffset>;
            inst fn get_EntityTag() -> __il::Gc<crate::System::Net::Http::Headers::EntityTagHeaderValue>;
            inst fn set_Date(value: crate::System::Nullable_1<crate::System::DateTimeOffset>);
            inst fn set_EntityTag(value: __il::Gc<crate::System::Net::Http::Headers::EntityTagHeaderValue>);
        }
    }
}

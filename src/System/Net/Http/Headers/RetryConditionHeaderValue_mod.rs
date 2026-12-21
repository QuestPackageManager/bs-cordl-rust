use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+Headers+RetryConditionHeaderValue")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "RetryConditionHeaderValue", feature = "System+Net+Http+Headers+RetryConditionHeaderValue")]
    class RetryConditionHeaderValue: __il::Il2CppObject {
        implements {
            crate::System::ICloneable,
        }
        fields {
            pub _Date_k__BackingField: crate::System::Nullable_1<crate::System::DateTimeOffset>,
            pub _Delta_k__BackingField: crate::System::Nullable_1<crate::System::TimeSpan>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_DateTimeOffset0(date: crate::System::DateTimeOffset);
            ctor fn New_TimeSpan1(delta: crate::System::TimeSpan);
            inst fn System_ICloneable_Clone() -> __il::Gc<__il::Il2CppObject> = "System.ICloneable.Clone";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn TryParse(input: __il::Gc<__il::Il2CppString>, parsedValue: __il::ByRefMut<__il::Gc<crate::System::Net::Http::Headers::RetryConditionHeaderValue>>) -> bool;
            inst fn _ctor_DateTimeOffset0(date: crate::System::DateTimeOffset) = ".ctor";
            inst fn _ctor_TimeSpan1(delta: crate::System::TimeSpan) = ".ctor";
            inst fn get_Date() -> crate::System::Nullable_1<crate::System::DateTimeOffset>;
            inst fn get_Delta() -> crate::System::Nullable_1<crate::System::TimeSpan>;
            inst fn set_Date(value: crate::System::Nullable_1<crate::System::DateTimeOffset>);
            inst fn set_Delta(value: crate::System::Nullable_1<crate::System::TimeSpan>);
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+Headers+RangeItemHeaderValue")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "RangeItemHeaderValue", feature = "System+Net+Http+Headers+RangeItemHeaderValue")]
    class RangeItemHeaderValue: __il::Il2CppObject {
        implements {
            crate::System::ICloneable,
        }
        fields {
            pub _From_k__BackingField: crate::System::Nullable_1<i64>,
            pub _To_k__BackingField: crate::System::Nullable_1<i64>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(from: crate::System::Nullable_1<i64>, to: crate::System::Nullable_1<i64>);
            inst fn System_ICloneable_Clone() -> __il::Gc<__il::Il2CppObject> = "System.ICloneable.Clone";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(from: crate::System::Nullable_1<i64>, to: crate::System::Nullable_1<i64>) = ".ctor";
            inst fn get_From() -> crate::System::Nullable_1<i64>;
            inst fn get_To() -> crate::System::Nullable_1<i64>;
            inst fn set_From(value: crate::System::Nullable_1<i64>);
            inst fn set_To(value: crate::System::Nullable_1<i64>);
        }
    }
}

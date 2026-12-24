use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+IMemberInfo")]
cordl_type! {
    #[il2cpp("Unity.Properties", "IMemberInfo", feature = "Unity+Properties+IMemberInfo")]
    interface IMemberInfo, contract = IMemberInfo_Methods {
        methods {
            virtual(5) fn GetCustomAttributes() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Attribute>>>;
            virtual(3) fn GetValue(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            virtual(4) fn SetValue(obj: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
            virtual(1) fn get_IsReadOnly() -> bool;
            virtual(0) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(2) fn get_ValueType() -> __il::Gc<crate::System::Type>;
        }
    }
}

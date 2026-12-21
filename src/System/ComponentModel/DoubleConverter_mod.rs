use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+DoubleConverter")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "DoubleConverter", feature = "System+ComponentModel+DoubleConverter")]
    class DoubleConverter: crate::System::ComponentModel::BaseNumberConverter {
        methods {
            virtual(19) fn FromString_NumberFormatInfo1(value: __il::Gc<__il::Il2CppString>, formatInfo: __il::Gc<crate::System::Globalization::NumberFormatInfo>) -> __il::Gc<__il::Il2CppObject> = "FromString";
            virtual(18) fn FromString_i32_0(value: __il::Gc<__il::Il2CppString>, radix: i32) -> __il::Gc<__il::Il2CppObject> = "FromString";
            ctor fn New();
            virtual(20) fn ToString(value: __il::Gc<__il::Il2CppObject>, formatInfo: __il::Gc<crate::System::Globalization::NumberFormatInfo>) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            virtual(16) fn get_AllowHex() -> bool;
            virtual(17) fn get_TargetType() -> __il::Gc<crate::System::Type>;
        }
    }
}

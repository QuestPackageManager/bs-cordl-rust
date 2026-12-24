use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+BaseNumberConverter")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "BaseNumberConverter", feature = "System+ComponentModel+BaseNumberConverter")]
    class BaseNumberConverter: crate::System::ComponentModel::TypeConverter, contract = BaseNumberConverter_Methods {
        methods {
            virtual(4) fn CanConvertFrom(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, sourceType: __il::Gc<crate::System::Type>) -> bool;
            virtual(5) fn CanConvertTo(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, destinationType: __il::Gc<crate::System::Type>) -> bool;
            virtual(6) fn ConvertFrom(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            virtual(7) fn ConvertTo(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            abstract(19) fn FromString_NumberFormatInfo1(value: __il::Gc<__il::Il2CppString>, formatInfo: __il::Gc<crate::System::Globalization::NumberFormatInfo>) -> __il::Gc<__il::Il2CppObject> = "FromString";
            abstract(18) fn FromString_i32_0(value: __il::Gc<__il::Il2CppString>, radix: i32) -> __il::Gc<__il::Il2CppObject> = "FromString";
            ctor fn New();
            abstract(20) fn ToString(value: __il::Gc<__il::Il2CppObject>, formatInfo: __il::Gc<crate::System::Globalization::NumberFormatInfo>) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            virtual(16) fn get_AllowHex() -> bool;
            abstract(17) fn get_TargetType() -> __il::Gc<crate::System::Type>;
        }
    }
}

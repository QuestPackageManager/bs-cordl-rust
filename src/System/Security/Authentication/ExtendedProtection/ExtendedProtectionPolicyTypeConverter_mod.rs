use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Security+Authentication+ExtendedProtection+ExtendedProtectionPolicyTypeConverter"
)]
cordl_type! {
    #[il2cpp("System.Security.Authentication.ExtendedProtection", "ExtendedProtectionPolicyTypeConverter", feature = "System+Security+Authentication+ExtendedProtection+ExtendedProtectionPolicyTypeConverter")]
    class ExtendedProtectionPolicyTypeConverter: crate::System::ComponentModel::TypeConverter {
        methods {
            virtual(5) fn CanConvertTo(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, destinationType: __il::Gc<crate::System::Type>) -> bool;
            virtual(7) fn ConvertTo(context: __il::Gc<crate::System::ComponentModel::ITypeDescriptorContext>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}

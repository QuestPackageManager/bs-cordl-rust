use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+Emit+FieldBuilder")]
cordl_type! {
    #[il2cpp("System.Reflection.Emit", "FieldBuilder", feature = "System+Reflection+Emit+FieldBuilder")]
    class FieldBuilder: crate::System::Reflection::FieldInfo {
        methods {
            virtual(14) fn GetCustomAttributes_Type__cordl_bool1(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            virtual(13) fn GetCustomAttributes__cordl_bool0(inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            virtual(26) fn GetValue(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            virtual(12) fn IsDefined(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> bool;
            virtual(28) fn SetValue(obj: __il::Gc<__il::Il2CppObject>, val: __il::Gc<__il::Il2CppObject>, invokeAttr: crate::System::Reflection::BindingFlags, binder: __il::Gc<crate::System::Reflection::Binder>, culture: __il::Gc<crate::System::Globalization::CultureInfo>);
            virtual(16) fn get_Attributes() -> crate::System::Reflection::FieldAttributes;
            virtual(9) fn get_DeclaringType() -> __il::Gc<crate::System::Type>;
            virtual(25) fn get_FieldHandle() -> crate::System::RuntimeFieldHandle;
            virtual(17) fn get_FieldType() -> __il::Gc<crate::System::Type>;
            virtual(8) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn get_ReflectedType() -> __il::Gc<crate::System::Type>;
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+Emit+PropertyBuilder")]
cordl_type! {
    #[il2cpp("System.Reflection.Emit", "PropertyBuilder", feature = "System+Reflection+Emit+PropertyBuilder")]
    class PropertyBuilder: crate::System::Reflection::PropertyInfo {
        methods {
            virtual(14) fn GetCustomAttributes_Type__cordl_bool1(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            virtual(13) fn GetCustomAttributes__cordl_bool0(inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            virtual(22) fn GetGetMethod(nonPublic: bool) -> __il::Gc<crate::System::Reflection::MethodInfo>;
            virtual(17) fn GetIndexParameters() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ParameterInfo>>>;
            virtual(25) fn GetSetMethod(nonPublic: bool) -> __il::Gc<crate::System::Reflection::MethodInfo>;
            virtual(27) fn GetValue(obj: __il::Gc<__il::Il2CppObject>, invokeAttr: crate::System::Reflection::BindingFlags, binder: __il::Gc<crate::System::Reflection::Binder>, index: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, culture: __il::Gc<crate::System::Globalization::CultureInfo>) -> __il::Gc<__il::Il2CppObject>;
            virtual(12) fn IsDefined(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> bool;
            virtual(29) fn SetValue(obj: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>, invokeAttr: crate::System::Reflection::BindingFlags, binder: __il::Gc<crate::System::Reflection::Binder>, index: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, culture: __il::Gc<crate::System::Globalization::CultureInfo>);
            virtual(18) fn get_CanRead() -> bool;
            virtual(19) fn get_CanWrite() -> bool;
            virtual(9) fn get_DeclaringType() -> __il::Gc<crate::System::Type>;
            virtual(8) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(16) fn get_PropertyType() -> __il::Gc<crate::System::Type>;
            virtual(10) fn get_ReflectedType() -> __il::Gc<crate::System::Type>;
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+Emit+ConstructorBuilder")]
cordl_type! {
    #[il2cpp("System.Reflection.Emit", "ConstructorBuilder", feature = "System+Reflection+Emit+ConstructorBuilder")]
    class ConstructorBuilder: crate::System::Reflection::ConstructorInfo {
        methods {
            virtual(14) fn GetCustomAttributes_Type__cordl_bool1(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            virtual(13) fn GetCustomAttributes__cordl_bool0(inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            virtual(18) fn GetMethodImplementationFlags() -> crate::System::Reflection::MethodImplAttributes;
            virtual(16) fn GetParameters() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ParameterInfo>>>;
            virtual(41) fn Invoke_BindingFlags_Binder_Il2CppArray_CultureInfo0(invokeAttr: crate::System::Reflection::BindingFlags, binder: __il::Gc<crate::System::Reflection::Binder>, parameters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, culture: __il::Gc<crate::System::Globalization::CultureInfo>) -> __il::Gc<__il::Il2CppObject> = "Invoke";
            virtual(33) fn Invoke_Il2CppObject_BindingFlags_Binder_Il2CppArray_CultureInfo1(obj: __il::Gc<__il::Il2CppObject>, invokeAttr: crate::System::Reflection::BindingFlags, binder: __il::Gc<crate::System::Reflection::Binder>, parameters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, culture: __il::Gc<crate::System::Globalization::CultureInfo>) -> __il::Gc<__il::Il2CppObject> = "Invoke";
            virtual(12) fn IsDefined(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> bool;
            virtual(17) fn get_Attributes() -> crate::System::Reflection::MethodAttributes;
            virtual(9) fn get_DeclaringType() -> __il::Gc<crate::System::Type>;
            virtual(34) fn get_MethodHandle() -> crate::System::RuntimeMethodHandle;
            virtual(8) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn get_ReflectedType() -> __il::Gc<crate::System::Type>;
        }
    }
}

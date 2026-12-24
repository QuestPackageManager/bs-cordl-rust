use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+PropertyInfo")]
cordl_type! {
    #[il2cpp("System.Reflection", "PropertyInfo", feature = "System+Reflection+PropertyInfo")]
    class PropertyInfo: crate::System::Reflection::MemberInfo, contract = PropertyInfo_Methods {
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn GetGetMethod_0() -> __il::Gc<crate::System::Reflection::MethodInfo> = "GetGetMethod";
            abstract(22) fn GetGetMethod__cordl_bool1(nonPublic: bool) -> __il::Gc<crate::System::Reflection::MethodInfo> = "GetGetMethod";
            virtual(2) fn GetHashCode() -> i32;
            abstract(17) fn GetIndexParameters() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ParameterInfo>>>;
            inst fn GetSetMethod_0() -> __il::Gc<crate::System::Reflection::MethodInfo> = "GetSetMethod";
            abstract(25) fn GetSetMethod__cordl_bool1(nonPublic: bool) -> __il::Gc<crate::System::Reflection::MethodInfo> = "GetSetMethod";
            abstract(27) fn GetValue_BindingFlags_Binder_Il2CppArray_CultureInfo2(obj: __il::Gc<__il::Il2CppObject>, invokeAttr: crate::System::Reflection::BindingFlags, binder: __il::Gc<crate::System::Reflection::Binder>, index: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, culture: __il::Gc<crate::System::Globalization::CultureInfo>) -> __il::Gc<__il::Il2CppObject> = "GetValue";
            virtual(26) fn GetValue_Il2CppArray1(obj: __il::Gc<__il::Il2CppObject>, index: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject> = "GetValue";
            inst fn GetValue_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject> = "GetValue";
            ctor fn New();
            abstract(29) fn SetValue_BindingFlags_Binder_Il2CppArray_CultureInfo2(obj: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>, invokeAttr: crate::System::Reflection::BindingFlags, binder: __il::Gc<crate::System::Reflection::Binder>, index: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, culture: __il::Gc<crate::System::Globalization::CultureInfo>) = "SetValue";
            virtual(28) fn SetValue_Il2CppArray1(obj: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>, index: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "SetValue";
            inst fn SetValue_Il2CppObject_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>) = "SetValue";
            inst fn _ctor() = ".ctor";
            abstract(18) fn get_CanRead() -> bool;
            abstract(19) fn get_CanWrite() -> bool;
            virtual(20) fn get_GetMethod() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            virtual(7) fn get_MemberType() -> crate::System::Reflection::MemberTypes;
            abstract(16) fn get_PropertyType() -> __il::Gc<crate::System::Type>;
            virtual(23) fn get_SetMethod() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            static fn op_Equality(left: __il::Gc<crate::System::Reflection::PropertyInfo>, right: __il::Gc<crate::System::Reflection::PropertyInfo>) -> bool;
            static fn op_Inequality(left: __il::Gc<crate::System::Reflection::PropertyInfo>, right: __il::Gc<crate::System::Reflection::PropertyInfo>) -> bool;
        }
    }
}

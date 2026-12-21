use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+RuntimeConstructorInfo")]
cordl_type! {
    #[il2cpp("System.Reflection", "RuntimeConstructorInfo", feature = "System+Reflection+RuntimeConstructorInfo")]
    class RuntimeConstructorInfo: crate::System::Reflection::ConstructorInfo {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub mhandle: crate::System::IntPtr,
            pub name: __il::Gc<__il::Il2CppString>,
            pub reftype: __il::Gc<crate::System::Type>,
        }
        methods {
            inst fn DoInvoke(obj: __il::Gc<__il::Il2CppObject>, invokeAttr: crate::System::Reflection::BindingFlags, binder: __il::Gc<crate::System::Reflection::Binder>, parameters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, culture: __il::Gc<crate::System::Globalization::CultureInfo>) -> __il::Gc<__il::Il2CppObject>;
            virtual(14) fn GetCustomAttributes_Type__cordl_bool1(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            virtual(13) fn GetCustomAttributes__cordl_bool0(inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            virtual(18) fn GetMethodImplementationFlags() -> crate::System::Reflection::MethodImplAttributes;
            inst fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            virtual(16) fn GetParameters() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ParameterInfo>>>;
            virtual(37) fn GetParametersCount() -> i32;
            virtual(36) fn GetParametersInternal() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ParameterInfo>>>;
            inst fn GetRuntimeModule() -> __il::Gc<crate::System::Reflection::RuntimeModule>;
            inst fn InternalInvoke_ByRefMut0(obj: __il::Gc<__il::Il2CppObject>, parameters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, exc: __il::ByRefMut<__il::Gc<crate::System::Exception>>) -> __il::Gc<__il::Il2CppObject> = "InternalInvoke";
            inst fn InternalInvoke__cordl_bool1(obj: __il::Gc<__il::Il2CppObject>, parameters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, wrapExceptions: bool) -> __il::Gc<__il::Il2CppObject> = "InternalInvoke";
            virtual(41) fn Invoke_BindingFlags_Binder_Il2CppArray_CultureInfo1(invokeAttr: crate::System::Reflection::BindingFlags, binder: __il::Gc<crate::System::Reflection::Binder>, parameters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, culture: __il::Gc<crate::System::Globalization::CultureInfo>) -> __il::Gc<__il::Il2CppObject> = "Invoke";
            virtual(33) fn Invoke_Il2CppObject_BindingFlags_Binder_Il2CppArray_CultureInfo0(obj: __il::Gc<__il::Il2CppObject>, invokeAttr: crate::System::Reflection::BindingFlags, binder: __il::Gc<crate::System::Reflection::Binder>, parameters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, culture: __il::Gc<crate::System::Globalization::CultureInfo>) -> __il::Gc<__il::Il2CppObject> = "Invoke";
            virtual(12) fn IsDefined(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> bool;
            ctor fn New();
            inst fn SerializationInvoke(target: __il::Gc<__il::Il2CppObject>, info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn SerializationToString() -> __il::Gc<__il::Il2CppString>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            virtual(17) fn get_Attributes() -> crate::System::Reflection::MethodAttributes;
            inst fn get_BindingFlags() -> crate::System::Reflection::BindingFlags;
            virtual(19) fn get_CallingConvention() -> crate::System::Reflection::CallingConventions;
            virtual(31) fn get_ContainsGenericParameters() -> bool;
            virtual(9) fn get_DeclaringType() -> __il::Gc<crate::System::Type>;
            virtual(35) fn get_IsSecurityCritical() -> bool;
            virtual(15) fn get_MetadataToken() -> i32;
            virtual(34) fn get_MethodHandle() -> crate::System::RuntimeMethodHandle;
            virtual(11) fn get_Module() -> __il::Gc<crate::System::Reflection::Module>;
            virtual(8) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn get_ReflectedType() -> __il::Gc<crate::System::Type>;
            inst fn get_ReflectedTypeInternal() -> __il::Gc<crate::System::RuntimeType>;
            static fn get_core_clr_security_level() -> i32;
            static fn get_metadata_token(method: __il::Gc<crate::System::Reflection::RuntimeConstructorInfo>) -> i32;
        }
    }
}

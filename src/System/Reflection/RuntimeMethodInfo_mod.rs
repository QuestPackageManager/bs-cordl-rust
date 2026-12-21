use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+RuntimeMethodInfo")]
cordl_type! {
    #[il2cpp("System.Reflection", "RuntimeMethodInfo", feature = "System+Reflection+RuntimeMethodInfo")]
    class RuntimeMethodInfo: crate::System::Reflection::MethodInfo {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub mhandle: crate::System::IntPtr,
            pub name: __il::Gc<__il::Il2CppString>,
            pub reftype: __il::Gc<crate::System::Type>,
        }
        methods {
            static fn ConvertValues(binder: __il::Gc<crate::System::Reflection::Binder>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, pinfo: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ParameterInfo>>>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, invokeAttr: crate::System::Reflection::BindingFlags);
            virtual(47) fn CreateDelegate_Il2CppObject1(delegateType: __il::Gc<crate::System::Type>, target: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Delegate> = "CreateDelegate";
            virtual(46) fn CreateDelegate_Type0(delegateType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Delegate> = "CreateDelegate";
            virtual(38) fn FormatNameAndSig(serialization: bool) -> __il::Gc<__il::Il2CppString>;
            virtual(45) fn GetBaseDefinition() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn GetBaseMethod() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            virtual(14) fn GetCustomAttributes_Type__cordl_bool1(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            virtual(13) fn GetCustomAttributes__cordl_bool0(inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            inst fn GetDllImportAttributeData() -> __il::Gc<crate::System::Reflection::CustomAttributeData>;
            virtual(30) fn GetGenericArguments() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>;
            virtual(43) fn GetGenericMethodDefinition() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn GetGenericMethodDefinition_impl() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            static fn GetMethodFromHandleInternalType(method_handle: crate::System::IntPtr, type_handle: crate::System::IntPtr) -> __il::Gc<crate::System::Reflection::MethodBase>;
            static fn GetMethodFromHandleInternalType_native(method_handle: crate::System::IntPtr, type_handle: crate::System::IntPtr, genericCheck: bool) -> __il::Gc<crate::System::Reflection::MethodBase>;
            static fn GetMethodFromHandleNoGenericCheck_RuntimeMethodHandle0(handle: crate::System::RuntimeMethodHandle) -> __il::Gc<crate::System::Reflection::MethodBase> = "GetMethodFromHandleNoGenericCheck";
            static fn GetMethodFromHandleNoGenericCheck_RuntimeTypeHandle1(handle: crate::System::RuntimeMethodHandle, reflectedType: crate::System::RuntimeTypeHandle) -> __il::Gc<crate::System::Reflection::MethodBase> = "GetMethodFromHandleNoGenericCheck";
            virtual(18) fn GetMethodImplementationFlags() -> crate::System::Reflection::MethodImplAttributes;
            inst fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn GetPInvoke(flags: __il::ByRefMut<crate::System::Reflection::PInvokeAttributes>, entryPoint: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, dllName: __il::ByRefMut<__il::Gc<__il::Il2CppString>>);
            virtual(16) fn GetParameters() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ParameterInfo>>>;
            virtual(37) fn GetParametersCount() -> i32;
            virtual(36) fn GetParametersInternal() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ParameterInfo>>>;
            inst fn GetPseudoCustomAttributes() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            inst fn GetPseudoCustomAttributesData() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::CustomAttributeData>>>;
            inst fn GetRuntimeModule() -> __il::Gc<crate::System::Reflection::RuntimeModule>;
            inst fn InternalInvoke(obj: __il::Gc<__il::Il2CppObject>, parameters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, exc: __il::ByRefMut<__il::Gc<crate::System::Exception>>) -> __il::Gc<__il::Il2CppObject>;
            virtual(33) fn Invoke(obj: __il::Gc<__il::Il2CppObject>, invokeAttr: crate::System::Reflection::BindingFlags, binder: __il::Gc<crate::System::Reflection::Binder>, parameters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, culture: __il::Gc<crate::System::Globalization::CultureInfo>) -> __il::Gc<__il::Il2CppObject>;
            virtual(12) fn IsDefined(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> bool;
            virtual(44) fn MakeGenericMethod(methodInstantiation: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn MakeGenericMethod_impl(types: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) -> __il::Gc<crate::System::Reflection::MethodInfo>;
            ctor fn New();
            inst fn SerializationToString() -> __il::Gc<__il::Il2CppString>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            virtual(17) fn get_Attributes() -> crate::System::Reflection::MethodAttributes;
            inst fn get_BindingFlags() -> crate::System::Reflection::BindingFlags;
            virtual(19) fn get_CallingConvention() -> crate::System::Reflection::CallingConventions;
            virtual(31) fn get_ContainsGenericParameters() -> bool;
            virtual(9) fn get_DeclaringType() -> __il::Gc<crate::System::Type>;
            virtual(28) fn get_IsGenericMethod() -> bool;
            virtual(29) fn get_IsGenericMethodDefinition() -> bool;
            virtual(35) fn get_IsSecurityCritical() -> bool;
            virtual(15) fn get_MetadataToken() -> i32;
            virtual(34) fn get_MethodHandle() -> crate::System::RuntimeMethodHandle;
            virtual(11) fn get_Module() -> __il::Gc<crate::System::Reflection::Module>;
            virtual(8) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn get_ReflectedType() -> __il::Gc<crate::System::Type>;
            inst fn get_ReflectedTypeInternal() -> __il::Gc<crate::System::RuntimeType>;
            virtual(41) fn get_ReturnParameter() -> __il::Gc<crate::System::Reflection::ParameterInfo>;
            virtual(42) fn get_ReturnType() -> __il::Gc<crate::System::Type>;
            static fn get_base_method(method: __il::Gc<crate::System::Reflection::RuntimeMethodInfo>, definition: bool) -> __il::Gc<crate::System::Reflection::RuntimeMethodInfo>;
            static fn get_core_clr_security_level() -> i32;
            static fn get_metadata_token(method: __il::Gc<crate::System::Reflection::RuntimeMethodInfo>) -> i32;
            static fn get_name(method: __il::Gc<crate::System::Reflection::MethodBase>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}

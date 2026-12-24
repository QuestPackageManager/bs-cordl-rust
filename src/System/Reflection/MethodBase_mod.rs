use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+MethodBase")]
cordl_type! {
    #[il2cpp("System.Reflection", "MethodBase", feature = "System+Reflection+MethodBase")]
    class MethodBase: crate::System::Reflection::MemberInfo, contract = MethodBase_Methods {
        methods {
            static fn ConstructParameters(parameterTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, callingConvention: crate::System::Reflection::CallingConventions, serialization: bool) -> __il::Gc<__il::Il2CppString>;
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(38) fn FormatNameAndSig(serialization: bool) -> __il::Gc<__il::Il2CppString>;
            virtual(30) fn GetGenericArguments() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>;
            virtual(2) fn GetHashCode() -> i32;
            static fn GetMethodFromHandle(handle: crate::System::RuntimeMethodHandle) -> __il::Gc<crate::System::Reflection::MethodBase>;
            abstract(18) fn GetMethodImplementationFlags() -> crate::System::Reflection::MethodImplAttributes;
            virtual(39) fn GetParameterTypes() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>;
            abstract(16) fn GetParameters() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ParameterInfo>>>;
            virtual(37) fn GetParametersCount() -> i32;
            virtual(36) fn GetParametersInternal() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ParameterInfo>>>;
            virtual(40) fn GetParametersNoCopy() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ParameterInfo>>>;
            abstract(33) fn Invoke_BindingFlags_Binder_Il2CppArray_CultureInfo1(obj: __il::Gc<__il::Il2CppObject>, invokeAttr: crate::System::Reflection::BindingFlags, binder: __il::Gc<crate::System::Reflection::Binder>, parameters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, culture: __il::Gc<crate::System::Globalization::CultureInfo>) -> __il::Gc<__il::Il2CppObject> = "Invoke";
            inst fn Invoke_Il2CppArray0(obj: __il::Gc<__il::Il2CppObject>, parameters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject> = "Invoke";
            ctor fn New();
            inst fn _ctor() = ".ctor";
            abstract(17) fn get_Attributes() -> crate::System::Reflection::MethodAttributes;
            virtual(19) fn get_CallingConvention() -> crate::System::Reflection::CallingConventions;
            virtual(31) fn get_ContainsGenericParameters() -> bool;
            inst fn get_IsAbstract() -> bool;
            inst fn get_IsConstructor() -> bool;
            inst fn get_IsFamily() -> bool;
            virtual(28) fn get_IsGenericMethod() -> bool;
            virtual(29) fn get_IsGenericMethodDefinition() -> bool;
            inst fn get_IsPrivate() -> bool;
            inst fn get_IsPublic() -> bool;
            virtual(35) fn get_IsSecurityCritical() -> bool;
            inst fn get_IsSpecialName() -> bool;
            inst fn get_IsStatic() -> bool;
            inst fn get_IsVirtual() -> bool;
            abstract(34) fn get_MethodHandle() -> crate::System::RuntimeMethodHandle;
            static fn op_Equality(left: __il::Gc<crate::System::Reflection::MethodBase>, right: __il::Gc<crate::System::Reflection::MethodBase>) -> bool;
            static fn op_Inequality(left: __il::Gc<crate::System::Reflection::MethodBase>, right: __il::Gc<crate::System::Reflection::MethodBase>) -> bool;
        }
    }
}

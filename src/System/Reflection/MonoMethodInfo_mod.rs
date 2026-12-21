use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+MonoMethodInfo")]
cordl_type! {
    #[il2cpp("System.Reflection", "MonoMethodInfo", feature = "System+Reflection+MonoMethodInfo")]
    struct MonoMethodInfo {
        fields {
            pub parent: __il::Gc<crate::System::Type>,
            pub ret: __il::Gc<crate::System::Type>,
            pub attrs: crate::System::Reflection::MethodAttributes,
            pub iattrs: crate::System::Reflection::MethodImplAttributes,
            pub callconv: crate::System::Reflection::CallingConventions,
        }
        methods {
            static fn GetAttributes(handle: crate::System::IntPtr) -> crate::System::Reflection::MethodAttributes;
            static fn GetCallingConvention(handle: crate::System::IntPtr) -> crate::System::Reflection::CallingConventions;
            static fn GetDeclaringType(handle: crate::System::IntPtr) -> __il::Gc<crate::System::Type>;
            static fn GetMethodImplementationFlags(handle: crate::System::IntPtr) -> crate::System::Reflection::MethodImplAttributes;
            static fn GetMethodInfo(handle: crate::System::IntPtr) -> crate::System::Reflection::MonoMethodInfo;
            static fn GetParametersInfo(handle: crate::System::IntPtr, member: __il::Gc<crate::System::Reflection::MemberInfo>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ParameterInfo>>>;
            static fn GetReturnParameterInfo(method: __il::Gc<crate::System::Reflection::RuntimeMethodInfo>) -> __il::Gc<crate::System::Reflection::ParameterInfo>;
            static fn GetReturnType(handle: crate::System::IntPtr) -> __il::Gc<crate::System::Type>;
            static fn get_method_attributes(handle: crate::System::IntPtr) -> i32;
            static fn get_method_info(handle: crate::System::IntPtr, info: __il::ByRefMut<crate::System::Reflection::MonoMethodInfo>);
            static fn get_parameter_info(handle: crate::System::IntPtr, member: __il::Gc<crate::System::Reflection::MemberInfo>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ParameterInfo>>>;
            static fn get_retval_marshal(handle: crate::System::IntPtr) -> __il::Gc<crate::System::Runtime::InteropServices::MarshalAsAttribute>;
        }
    }
}

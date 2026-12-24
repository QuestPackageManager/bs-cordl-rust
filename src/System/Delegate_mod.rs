use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Delegate")]
cordl_type! {
    #[il2cpp("System", "Delegate", feature = "System+Delegate")]
    class Delegate: __il::Il2CppObject, contract = Delegate_Methods {
        implements {
            crate::System::ICloneable,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub method_ptr: crate::System::IntPtr,
            pub invoke_impl: crate::System::IntPtr,
            pub m_target: __il::Gc<__il::Il2CppObject>,
            pub method: crate::System::IntPtr,
            pub delegate_trampoline: crate::System::IntPtr,
            pub extra_arg: crate::System::IntPtr,
            pub method_code: crate::System::IntPtr,
            pub interp_method: crate::System::IntPtr,
            pub interp_invoke_impl: crate::System::IntPtr,
            pub method_info: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub original_method_info: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub data: __il::Gc<crate::System::DelegateData>,
            pub method_is_virtual: bool,
        }
        methods {
            static fn AllocDelegateLike_internal(d: __il::Gc<crate::System::Delegate>) -> __il::Gc<crate::System::MulticastDelegate>;
            virtual(7) fn Clone() -> __il::Gc<__il::Il2CppObject>;
            virtual(11) fn CombineImpl(d: __il::Gc<crate::System::Delegate>) -> __il::Gc<crate::System::Delegate>;
            static fn Combine_Delegate_Delegate0(a: __il::Gc<crate::System::Delegate>, b: __il::Gc<crate::System::Delegate>) -> __il::Gc<crate::System::Delegate> = "Combine";
            static fn Combine_Il2CppArray1(delegates: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Delegate>>>) -> __il::Gc<crate::System::Delegate> = "Combine";
            static fn CreateDelegate_Il2CppObject_Il2CppString4(_cordl_type: __il::Gc<crate::System::Type>, target: __il::Gc<__il::Il2CppObject>, method: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Delegate> = "CreateDelegate";
            static fn CreateDelegate_Il2CppObject_Il2CppString__cordl_bool8(_cordl_type: __il::Gc<crate::System::Type>, target: __il::Gc<__il::Il2CppObject>, method: __il::Gc<__il::Il2CppString>, ignoreCase: bool) -> __il::Gc<crate::System::Delegate> = "CreateDelegate";
            static fn CreateDelegate_Il2CppObject_Il2CppString__cordl_bool__cordl_bool7(_cordl_type: __il::Gc<crate::System::Type>, target: __il::Gc<__il::Il2CppObject>, method: __il::Gc<__il::Il2CppString>, ignoreCase: bool, throwOnBindFailure: bool) -> __il::Gc<crate::System::Delegate> = "CreateDelegate";
            static fn CreateDelegate_Il2CppObject_MethodInfo1(_cordl_type: __il::Gc<crate::System::Type>, firstArgument: __il::Gc<__il::Il2CppObject>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Delegate> = "CreateDelegate";
            static fn CreateDelegate_Il2CppObject_MethodInfo__cordl_bool__cordl_bool0(_cordl_type: __il::Gc<crate::System::Type>, firstArgument: __il::Gc<__il::Il2CppObject>, method: __il::Gc<crate::System::Reflection::MethodInfo>, throwOnBindFailure: bool, allowClosed: bool) -> __il::Gc<crate::System::Delegate> = "CreateDelegate";
            static fn CreateDelegate_MethodInfo3(_cordl_type: __il::Gc<crate::System::Type>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Delegate> = "CreateDelegate";
            static fn CreateDelegate_MethodInfo__cordl_bool2(_cordl_type: __il::Gc<crate::System::Type>, method: __il::Gc<crate::System::Reflection::MethodInfo>, throwOnBindFailure: bool) -> __il::Gc<crate::System::Delegate> = "CreateDelegate";
            static fn CreateDelegate_Type_Il2CppString6(_cordl_type: __il::Gc<crate::System::Type>, target: __il::Gc<crate::System::Type>, method: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Delegate> = "CreateDelegate";
            static fn CreateDelegate_Type_Il2CppString__cordl_bool__cordl_bool5(_cordl_type: __il::Gc<crate::System::Type>, target: __il::Gc<crate::System::Type>, method: __il::Gc<__il::Il2CppString>, ignoreCase: bool, throwOnBindFailure: bool) -> __il::Gc<crate::System::Delegate> = "CreateDelegate";
            static fn CreateDelegate_internal(_cordl_type: __il::Gc<crate::System::Type>, target: __il::Gc<__il::Il2CppObject>, info: __il::Gc<crate::System::Reflection::MethodInfo>, throwOnBindFailure: bool) -> __il::Gc<crate::System::Delegate>;
            inst fn DynamicInvoke(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            virtual(6) fn DynamicInvokeImpl(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn GetCandidateMethod(_cordl_type: __il::Gc<crate::System::Type>, target: __il::Gc<crate::System::Type>, method: __il::Gc<__il::Il2CppString>, bflags: crate::System::Reflection::BindingFlags, ignoreCase: bool, throwOnBindFailure: bool) -> __il::Gc<crate::System::Reflection::MethodInfo>;
            virtual(2) fn GetHashCode() -> i32;
            virtual(10) fn GetInvocationList() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Delegate>>>;
            virtual(8) fn GetMethodImpl() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            virtual(9) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn GetVirtualMethod_internal() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn InitializeDelegateData();
            static fn Remove(source: __il::Gc<crate::System::Delegate>, value: __il::Gc<crate::System::Delegate>) -> __il::Gc<crate::System::Delegate>;
            virtual(12) fn RemoveImpl(d: __il::Gc<crate::System::Delegate>) -> __il::Gc<crate::System::Delegate>;
            static fn arg_type_match(delArgType: __il::Gc<crate::System::Type>, argType: __il::Gc<crate::System::Type>) -> bool;
            static fn arg_type_match_this(delArgType: __il::Gc<crate::System::Type>, argType: __il::Gc<crate::System::Type>, boxedThis: bool) -> bool;
            inst fn get_Method() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn get_Target() -> __il::Gc<__il::Il2CppObject>;
            static fn op_Equality(d1: __il::Gc<crate::System::Delegate>, d2: __il::Gc<crate::System::Delegate>) -> bool;
            static fn op_Inequality(d1: __il::Gc<crate::System::Delegate>, d2: __il::Gc<crate::System::Delegate>) -> bool;
            static fn return_type_match(delReturnType: __il::Gc<crate::System::Type>, returnType: __il::Gc<crate::System::Type>) -> bool;
        }
    }
}

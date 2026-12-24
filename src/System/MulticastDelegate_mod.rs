use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+MulticastDelegate")]
cordl_type! {
    #[il2cpp("System", "MulticastDelegate", feature = "System+MulticastDelegate")]
    class MulticastDelegate: crate::System::Delegate, contract = MulticastDelegate_Methods {
        fields {
            pub delegates: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Delegate>>>,
        }
        methods {
            inst fn CombineImpl(follow: __il::Gc<crate::System::Delegate>) -> __il::Gc<crate::System::Delegate>;
            inst fn DynamicInvokeImpl(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            inst fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn GetHashCode() -> i32;
            inst fn GetInvocationList() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Delegate>>>;
            virtual(8) fn GetMethodImpl() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            virtual(9) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn LastIndexOf(haystack: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Delegate>>>, needle: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Delegate>>>) -> i32;
            inst fn RemoveImpl(value: __il::Gc<crate::System::Delegate>) -> __il::Gc<crate::System::Delegate>;
        }
    }
}

use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+MethodInfo")]
cordl_type! {
    #[il2cpp("System.Reflection", "MethodInfo", feature = "System+Reflection+MethodInfo")]
    class MethodInfo: crate::System::Reflection::MethodBase, contract = MethodInfo_Methods {
        methods {
            virtual(47) fn CreateDelegate_Il2CppObject1(delegateType: __il::Gc<crate::System::Type>, target: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Delegate> = "CreateDelegate";
            virtual(46) fn CreateDelegate_Type0(delegateType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Delegate> = "CreateDelegate";
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            abstract(45) fn GetBaseDefinition() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            virtual(30) fn GetGenericArguments() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>;
            virtual(43) fn GetGenericMethodDefinition() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            virtual(2) fn GetHashCode() -> i32;
            virtual(44) fn MakeGenericMethod(typeArguments: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) -> __il::Gc<crate::System::Reflection::MethodInfo>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(48) fn get_GenericParameterCount() -> i32;
            virtual(7) fn get_MemberType() -> crate::System::Reflection::MemberTypes;
            virtual(41) fn get_ReturnParameter() -> __il::Gc<crate::System::Reflection::ParameterInfo>;
            virtual(42) fn get_ReturnType() -> __il::Gc<crate::System::Type>;
            static fn op_Equality(left: __il::Gc<crate::System::Reflection::MethodInfo>, right: __il::Gc<crate::System::Reflection::MethodInfo>) -> bool;
            static fn op_Inequality(left: __il::Gc<crate::System::Reflection::MethodInfo>, right: __il::Gc<crate::System::Reflection::MethodInfo>) -> bool;
        }
    }
}
